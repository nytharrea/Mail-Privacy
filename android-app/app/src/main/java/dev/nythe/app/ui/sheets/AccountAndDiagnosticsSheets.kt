package dev.nythe.app.ui.sheets

import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.widget.Toast
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.NytheRustBridge
import dev.nythe.app.core.uniffi.*
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.*
import dev.nythe.app.ui.theme.LocalNytheSemanticColors
import dev.nythe.app.ui.theme.NytheIcons

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AccountBottomSheet(
    userAccount: UiUserAccount,
    accessKeys: List<UiAccessKey>,
    passkeys: List<UiPasskeyCredential> = emptyList(),
    aliasCount: Int,
    onDismiss: () -> Unit,
    onSendAccountOtp: () -> Unit = {},
    onVerifyAccountOtp: (String) -> Unit = {},
    onChangePassword: (String, String) -> Unit,
    onChangeEmail: (String, String) -> Unit,
    onInitiateTotp: () -> Unit,
    onConfirmTotp: (String) -> Unit,
    onDisableTotp: (String) -> Unit,
    onRegisterPasskey: (Context) -> Unit = {},
    onDeletePasskey: (String) -> Unit = {},
    onCreateAccessKey: (String, Int?) -> Unit,
    onClearNewAccessKeyToken: () -> Unit,
    onDeleteAccessKey: (String) -> Unit,
    onExportAliasesCsv: ((String) -> Unit) -> Unit,
    onImportAliasesCsv: (String) -> Unit = {},
    onRequestDeleteAccount: (String) -> Unit = {},
    onConfirmDeleteAccount: (String) -> Unit = {}
) {
    val context = LocalContext.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalNytheSemanticColors.current

    var showChangePassword by remember { mutableStateOf(false) }
    var showChangeEmail by remember { mutableStateOf(false) }
    var showCreateKey by remember { mutableStateOf(false) }
    var deletingAccessKey by remember { mutableStateOf<CredentialCardSchemaRecord?>(null) }
    var deletingPasskey by remember { mutableStateOf<CredentialCardSchemaRecord?>(null) }
    var totpConfirmInput by remember { mutableStateOf("") }
    var accountOtpInput by remember { mutableStateOf("") }
    var showDisableTotp by remember { mutableStateOf(false) }
    var exportedCsv by remember { mutableStateOf<String?>(null) }
    var showImportCsv by remember { mutableStateOf(false) }
    var showDeleteAccount by remember { mutableStateOf(false) }

    val schema = remember(userAccount, accessKeys, passkeys, aliasCount) {
        uniffiPresentAccountSheetSchema(userAccount, accessKeys, passkeys, aliasCount.toUInt())
    }

    val saveBackupTxt = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("text/plain")) { uri: Uri? ->
        (context as? dev.nythe.app.ui.MainActivity)?.setExternalDocumentFlow(false)
        if (uri != null && userAccount.totpBackupCodes.isNotBlank()) {
            runCatching {
                val doc = uniffiFormatTotpBackupCodes(userAccount.email, userAccount.totpBackupCodes)
                context.contentResolver.openOutputStream(uri)?.use { it.write(doc.toByteArray(Charsets.UTF_8)) }
            }.onSuccess { Toast.makeText(context, "Backup codes saved as .txt", Toast.LENGTH_SHORT).show() }
                .onFailure { Toast.makeText(context, "Failed to save backup codes", Toast.LENGTH_SHORT).show() }
        }
    }

    NytheSheetScaffold("Account & Security", schema.subtitle, onDismiss = onDismiss) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            NytheCard(radius = 16.dp, contentPadding = PaddingValues(16.dp), spacing = 7.dp) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("Subscription Status", fontWeight = FontWeight.SemiBold, fontSize = 15.sp, color = scheme.onSurface)
                    NythePillBadge(schema.subBadge, semantics.forwardedContainer, semantics.onForwardedContainer)
                }
                schema.subValidUntilLine?.let { Text(it, fontSize = 12.5.sp, color = scheme.onSurfaceVariant) }
                schema.primaryEmailLine?.let { Text(it, fontSize = 12.5.sp, color = scheme.onSurface) }
                schema.accountIdLine?.let { line ->
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        SelectionContainer(Modifier.weight(1f)) { Text(line, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant) }
                        Surface(
                            shape = RoundedCornerShape(9.dp),
                            color = scheme.surfaceContainerHigh,
                            modifier = Modifier.clip(RoundedCornerShape(9.dp)).clickable {
                                copyToClipboard(context, "Nythe Account ID", userAccount.id.ifBlank { line }, "Account ID copied")
                            }
                        ) {
                            Text("Copy ID", fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.primary, modifier = Modifier.padding(horizontal = 9.dp, vertical = 5.dp))
                        }
                    }
                }
            }

            if (!userAccount.isActive) {
                NytheCard(containerColor = scheme.errorContainer, borderColor = scheme.error, spacing = 10.dp) {
                    Text("Verify Your Primary Email Address", fontWeight = FontWeight.Bold, fontSize = 14.sp, color = scheme.onErrorContainer)
                    Text("Enter the 6-digit OTP sent to your primary email to activate forwarding:", fontSize = 12.sp, color = scheme.onErrorContainer)
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        NytheInputField(accountOtpInput, { accountOtpInput = uniffiExtractDigitsClamped(it, 6u) }, label = "6-Digit OTP", modifier = Modifier.weight(1f))
                        Button(enabled = uniffiIsValidSixDigitOtp(accountOtpInput), onClick = { onVerifyAccountOtp(accountOtpInput) }) { Text("Verify") }
                    }
                    TextButton(onClick = onSendAccountOtp) { Text("Resend OTP Code") }
                }
            }

            NytheSectionHeader("Security & Credentials")
            NytheSettingsGroupCard {
                schema.credentialsRows.forEachIndexed { idx, row ->
                    if (idx > 0) NytheGroupDivider()
                    NytheSchemaRow(row) {
                        when (row.actionKey) {
                            "change_email" -> showChangeEmail = true
                            "change_password" -> showChangePassword = true
                        }
                    }
                }
            }

            NytheCard(radius = 16.dp, spacing = 10.dp) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.weight(1f)) {
                        NytheIconBox(NytheIcons.ShieldCheck, resolveSchemaToneColor(schema.totpTone))
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                Text("2FA Authenticator", fontWeight = FontWeight.SemiBold, fontSize = 14.5.sp, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                NythePillBadge("TOTP", scheme.surfaceContainerHigh, scheme.onSurfaceVariant)
                            }
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                                Box(Modifier.size(7.dp).clip(CircleShape).background(if (userAccount.totpEnabled) semantics.forwarded else scheme.outline))
                                Text(schema.totpStatusLabel, fontSize = 12.sp, fontWeight = FontWeight.Medium, color = if (userAccount.totpEnabled) semantics.forwarded else scheme.onSurfaceVariant)
                            }
                        }
                    }
                    if (userAccount.totpEnabled) {
                        OutlinedButton(onClick = { showDisableTotp = true }, shape = RoundedCornerShape(10.dp), border = BorderStroke(0.75.dp, scheme.error), modifier = Modifier.heightIn(min = 36.dp)) { Text(schema.totpActionLabel, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.error) }
                    } else {
                        FilledTonalButton(onClick = onInitiateTotp, shape = RoundedCornerShape(10.dp), modifier = Modifier.heightIn(min = 36.dp)) { Text(schema.totpActionLabel, fontSize = 12.sp, fontWeight = FontWeight.SemiBold) }
                    }
                }

                if (userAccount.totpSetupSecret.isNotBlank()) {
                    val qrUri = remember(userAccount.totpSetupUri, userAccount.totpSetupSecret, userAccount.email) {
                        uniffiTotpOtpauthUri(userAccount.totpSetupUri, userAccount.email, userAccount.totpSetupSecret)
                    }
                    HorizontalDivider(color = scheme.outlineVariant.copy(alpha = 0.4f))
                    Text("Scan QR code or copy setup key into your authenticator app:", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) { TotpQrCodeView(qrUri, Modifier.size(152.dp)) }
                    NytheCard(radius = 10.dp, containerColor = scheme.surfaceContainerHigh, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp)) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            SelectionContainer(Modifier.weight(1f)) { Text(userAccount.totpSetupSecret, fontSize = 12.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.primary) }
                            IconButton(onClick = { copyToClipboard(context, "TOTP Secret", userAccount.totpSetupSecret, "TOTP secret copied") }, modifier = Modifier.size(36.dp)) { Icon(NytheIcons.Copy, "Copy Secret Key", modifier = Modifier.size(16.dp)) }
                        }
                    }
                    FilledTonalButton(
                        onClick = { runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(qrUri))) }.onFailure { Toast.makeText(context, "No authenticator app found for otpauth:// links", Toast.LENGTH_SHORT).show() } },
                        modifier = Modifier.fillMaxWidth().height(38.dp), shape = RoundedCornerShape(10.dp)
                    ) { Icon(NytheIcons.External, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text("Open in Authenticator App", fontSize = 12.sp) }
                    var totpEpochSecs by remember(userAccount.totpSetupSecret) { mutableStateOf(System.currentTimeMillis() / 1000L) }
                    LaunchedEffect(userAccount.totpSetupSecret) {
                        while (true) {
                            totpEpochSecs = System.currentTimeMillis() / 1000L
                            kotlinx.coroutines.delay(1000L)
                        }
                    }
                    val totpPreview = remember(userAccount.totpSetupSecret, totpEpochSecs) { uniffiTotpPreview(userAccount.totpSetupSecret, totpEpochSecs) }
                    if (totpPreview.valid) {
                        NytheCard(radius = 10.dp, containerColor = semantics.forwardedContainer, borderColor = semantics.forwarded.copy(alpha = 0.35f), contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp)) {
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                Column {
                                    Text("Rust RFC-6238 Live Code (${totpPreview.remainingSecs}s)", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = semantics.onForwardedContainer)
                                    Text(
                                        totpPreview.code,
                                        style = MaterialTheme.typography.titleMedium.copy(
                                            fontSize = 16.sp,
                                            fontFamily = FontFamily.Monospace,
                                            fontWeight = FontWeight.Bold,
                                            letterSpacing = 2.sp,
                                            fontFeatureSettings = "tnum"
                                        ),
                                        color = semantics.onForwardedContainer
                                    )
                                }
                                FilledTonalButton(onClick = { totpConfirmInput = totpPreview.code }, shape = RoundedCornerShape(8.dp)) { Text("Fill Code", fontSize = 12.sp, fontWeight = FontWeight.SemiBold) }
                            }
                        }
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        NytheInputField(totpConfirmInput, { totpConfirmInput = uniffiExtractDigitsClamped(it, 6u) }, label = "6-Digit Code", modifier = Modifier.weight(1f))
                        Button(enabled = uniffiIsValidSixDigitOtp(totpConfirmInput), shape = RoundedCornerShape(11.dp), onClick = { onConfirmTotp(totpConfirmInput) }) { Text("Confirm") }
                    }
                }

                if (userAccount.totpBackupCodes.isNotBlank()) {
                    NytheCard(radius = 12.dp, containerColor = scheme.surfaceContainerHigh, contentPadding = PaddingValues(12.dp)) {
                        Text("Backup Recovery Codes (Save in a secure place):", fontWeight = FontWeight.Bold, fontSize = 12.sp)
                        SelectionContainer { Text(userAccount.totpBackupCodes, fontFamily = FontFamily.Monospace, fontSize = 12.sp, color = scheme.primary) }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            FilledTonalButton(onClick = { copyToClipboard(context, "Nythe 2FA Backup Codes", userAccount.totpBackupCodes, "Backup codes copied") }, modifier = Modifier.weight(1f), shape = RoundedCornerShape(10.dp)) { Icon(NytheIcons.Copy, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text("Copy Codes", fontSize = 12.sp) }
                            Button(onClick = {
                                (context as? dev.nythe.app.ui.MainActivity)?.setExternalDocumentFlow(true)
                                runCatching { saveBackupTxt.launch("nythe-2fa-backup-codes.txt") }.onFailure {
                                    (context as? dev.nythe.app.ui.MainActivity)?.setExternalDocumentFlow(false)
                                    Toast.makeText(context, "Could not open file picker", Toast.LENGTH_SHORT).show()
                                }
                            }, modifier = Modifier.weight(1f), shape = RoundedCornerShape(10.dp)) { Icon(NytheIcons.Download, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text("Save .txt", fontSize = 12.sp) }
                        }
                    }
                }
            }

            NytheSectionHeader("Passkeys (WebAuthn)", countBadge = schema.passkeyCards.size, actionText = "Add Passkey") { onRegisterPasskey(context) }
            if (schema.passkeyCards.isEmpty()) {
                NytheCard {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        NytheIconBox(NytheIcons.Passkey, scheme.primary)
                        Column(Modifier.weight(1f)) {
                            Text("Passwordless Sign-In", fontWeight = FontWeight.SemiBold, fontSize = 14.sp, color = scheme.onSurface)
                            Text("Register a device passkey via Android Credential Manager for biometric sign-in.", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                        }
                    }
                }
            } else {
                schema.passkeyCards.forEach { card -> CredentialCardRow(card, "Delete Passkey") { deletingPasskey = card } }
            }

            NytheSectionHeader("Access Keys", countBadge = schema.accessKeyCards.size, actionText = "New Key") { showCreateKey = true }
            if (userAccount.newlyCreatedAccessKeyToken.isNotBlank()) {
                NytheCard(containerColor = scheme.primaryContainer, borderColor = scheme.primary.copy(alpha = 0.4f)) {
                    Text("New Access Key (Shown only once):", fontWeight = FontWeight.Bold, fontSize = 13.sp, color = scheme.onPrimaryContainer)
                    SelectionContainer { Text(userAccount.newlyCreatedAccessKeyToken, fontFamily = FontFamily.Monospace, fontSize = 12.sp, color = scheme.onPrimaryContainer) }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Button(onClick = { copyToClipboard(context, "Nythe Access Key", userAccount.newlyCreatedAccessKeyToken, "Access key copied") }, shape = RoundedCornerShape(10.dp)) { Text("Copy Key") }
                        TextButton(onClick = onClearNewAccessKeyToken) { Text("Hide") }
                    }
                }
            }
            schema.accessKeyCards.forEach { card -> CredentialCardRow(card, "Delete Key") { deletingAccessKey = card } }

            NytheSectionHeader("Alias CSV Import & Export")
            NytheSettingsGroupCard {
                schema.csvRows.forEachIndexed { idx, row ->
                    if (idx > 0) NytheGroupDivider()
                    NytheSchemaRow(row) {
                        when (row.actionKey) {
                            "export_csv" -> onExportAliasesCsv { exportedCsv = it }
                            "import_csv" -> showImportCsv = true
                        }
                    }
                }
            }

            NytheSectionHeader("Danger Zone")
            NytheSchemaRow(schema.dangerRow, grouped = false) { showDeleteAccount = true }
        }
    }

    if (showChangePassword) {
        var oldPw by remember { mutableStateOf("") }; var newPw by remember { mutableStateOf("") }
        val pwEval = remember(newPw) { uniffiEvaluatePasswordLength(newPw, 12u) }
        NytheModernDialog("Change Password", "Enter your current password and choose a strong new password (12+ characters).", NytheIcons.Lock, confirmText = "Update", confirmEnabled = uniffiCanSubmitPasswordChange(oldPw, newPw), onConfirm = { showChangePassword = false; onChangePassword(oldPw, newPw) }, onDismiss = { showChangePassword = false }) {
            NytheInputField(oldPw, { oldPw = it }, label = "Current Password", isPassword = true)
            NytheInputField(newPw, { newPw = it }, label = "New Password (12+ chars)", isPassword = true)
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                LinearProgressIndicator(
                    progress = { pwEval.progress },
                    color = if (pwEval.meetsMinimum) scheme.primary else scheme.secondary,
                    trackColor = scheme.surfaceContainerHigh,
                    modifier = Modifier.weight(1f).height(4.dp)
                )
                Text(
                    uniffiFormatPasswordCounter(pwEval.length, pwEval.minLen, pwEval.meetsMinimum),
                    fontSize = 11.sp, fontFamily = FontFamily.Monospace,
                    color = if (pwEval.meetsMinimum) scheme.primary else scheme.onSurfaceVariant
                )
            }
        }
    }
    if (showChangeEmail) {
        var newEm by remember { mutableStateOf(userAccount.email) }; var curPw by remember { mutableStateOf("") }
        NytheModernDialog("Change Primary Email", if (userAccount.hasPassword) "Update your primary account email address." else "Verify with your Passkey if step-up auth is required.", NytheIcons.Mail, confirmText = "Update", confirmEnabled = uniffiIsValidEmailInput(newEm), onConfirm = { showChangeEmail = false; onChangeEmail(newEm, curPw) }, onDismiss = { showChangeEmail = false }) {
            NytheInputField(newEm, { newEm = it }, label = "New Email Address")
            if (userAccount.hasPassword) NytheInputField(curPw, { curPw = it }, label = "Current Password (optional if Passkey verified)", isPassword = true)
        }
    }
    if (showCreateKey) {
        val expiryOptions = remember { uniffiAccessKeyExpiryOptions().map { it.code to it.label } }
        var keyName by remember { mutableStateOf("") }; var nameError by remember { mutableStateOf(false) }
        var selectedExpiryDays by remember { mutableIntStateOf(365) }
        NytheModernDialog("New Access Key", "Create a scoped API Access Key for your account.", NytheIcons.KeyRound, confirmText = "Create Key", onConfirm = {
            if (keyName.trim().isEmpty()) nameError = true else { showCreateKey = false; onCreateAccessKey(keyName.trim(), selectedExpiryDays) }
        }, onDismiss = { showCreateKey = false }) {
            NytheInputField(keyName, { keyName = it; if (it.isNotBlank()) nameError = false }, label = "Key Name", placeholder = "e.g. Work Laptop, CLI", isError = nameError)
            if (nameError) Text("Key name is required", fontSize = 12.sp, color = scheme.error)
            @OptIn(ExperimentalLayoutApi::class)
            FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                expiryOptions.forEach { (days, label) ->
                    val selected = selectedExpiryDays == days
                    Surface(
                        shape = RoundedCornerShape(10.dp),
                        color = if (selected) scheme.primary.copy(alpha = 0.16f) else scheme.surfaceContainerHigh,
                        border = if (selected) BorderStroke(1.dp, scheme.primary) else null,
                        modifier = Modifier.clip(RoundedCornerShape(10.dp)).clickable { selectedExpiryDays = days }
                    ) {
                        Text(label, fontSize = 12.sp, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium, color = if (selected) scheme.primary else scheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 11.dp, vertical = 7.dp))
                    }
                }
            }
        }
    }
    deletingAccessKey?.let { key ->
        NytheModernDialog("Delete Access Key", key.deletePrompt, NytheIcons.Trash2, scheme.error, "Delete", isDestructive = true, onConfirm = { val id = key.id; deletingAccessKey = null; onDeleteAccessKey(id) }, onDismiss = { deletingAccessKey = null }) {}
    }
    deletingPasskey?.let { pk ->
        NytheModernDialog("Delete Passkey", pk.deletePrompt, NytheIcons.Trash2, scheme.error, "Delete", isDestructive = true, onConfirm = { val id = pk.id; deletingPasskey = null; onDeletePasskey(id) }, onDismiss = { deletingPasskey = null }) {}
    }
    if (showDisableTotp) {
        var otp by remember { mutableStateOf("") }
        NytheModernDialog("Disable 2FA", "Enter your current 6-digit authenticator code to disable TOTP.", NytheIcons.ShieldCheck, scheme.error, "Disable", uniffiIsValidSixDigitOtp(otp), isDestructive = true, onConfirm = { showDisableTotp = false; onDisableTotp(otp) }, onDismiss = { showDisableTotp = false }) {
            NytheInputField(otp, { otp = uniffiExtractDigitsClamped(it, 6u) }, label = "6-Digit 2FA Code")
        }
    }
    exportedCsv?.let { csv ->
        NytheModernDialog("Aliases CSV Export", "Copy your exported aliases CSV below:", NytheIcons.Download, confirmText = "Copy CSV", onConfirm = { copyToClipboard(context, "Nythe Aliases CSV", csv, "CSV copied"); exportedCsv = null }, dismissText = "Close", onDismiss = { exportedCsv = null }) { NytheMonoScrollBox(csv) }
    }
    if (showImportCsv) {
        var csvInput by remember { mutableStateOf("") }
        NytheModernDialog("Import Aliases from CSV", "Paste CSV lines: alias,description,enabled,recipients", NytheIcons.Upload, confirmText = "Import", confirmEnabled = csvInput.isNotBlank(), onConfirm = { val c = csvInput; showImportCsv = false; onImportAliasesCsv(c) }, onDismiss = { showImportCsv = false }) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                Surface(
                    shape = RoundedCornerShape(10.dp),
                    color = scheme.primary.copy(alpha = 0.16f),
                    border = BorderStroke(0.75.dp, scheme.primary.copy(alpha = 0.7f)),
                    modifier = Modifier.clip(RoundedCornerShape(10.dp)).clickable {
                        val clip = (context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.trim().orEmpty()
                        if (clip.isNotEmpty()) csvInput = clip
                    }
                ) {
                    Text("Paste CSV", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.primary, modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp))
                }
            }
            NytheInputField(csvInput, { csvInput = it }, placeholder = "alias,description,enabled,recipients\nshop@mydomain.com,Shopping,true,me@proton.me", singleLine = false, minLines = 5, maxLines = 9)
        }
    }
    if (showDeleteAccount) {
        var stepPw by remember { mutableStateOf("") }; var confirmCode by remember { mutableStateOf("") }
        val expected = userAccount.deleteAccountOtp
        NytheModernDialog(
            "Delete Account", "WARNING: Permanently deletes your account and all aliases.", NytheIcons.Trash, scheme.error,
            if (expected.isBlank()) "Request Code" else "Permanently Delete",
            uniffiCanSubmitAccountDeletion(expected, userAccount.hasPassword, stepPw, confirmCode), isDestructive = true,
            onConfirm = { if (expected.isBlank()) onRequestDeleteAccount(stepPw) else { showDeleteAccount = false; onConfirmDeleteAccount(confirmCode.trim()) } },
            onDismiss = { showDeleteAccount = false }
        ) {
            if (expected.isBlank()) {
                if (userAccount.hasPassword) NytheInputField(stepPw, { stepPw = it }, label = "Enter Current Password", isPassword = true)
                else Text("Tap Request Code to verify via Passkey and generate a confirmation code.", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
            } else {
                Text("Enter confirmation code: $expected", fontSize = 13.sp, fontWeight = FontWeight.Bold, color = scheme.error)
                NytheInputField(confirmCode, { confirmCode = it.take(8) }, label = "8-Symbol Confirmation Code")
            }
        }
    }
}

@Composable
private fun CredentialCardRow(card: CredentialCardSchemaRecord, deleteDesc: String, onDelete: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    NytheCard {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
            Column(Modifier.weight(1f)) {
                Text(card.title, fontWeight = FontWeight.SemiBold, fontSize = 14.5.sp, color = scheme.onSurface)
                Text(card.idLine, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant)
                Text(card.metaLine, fontSize = 12.sp, color = scheme.onSurfaceVariant)
            }
            IconButton(onClick = onDelete, modifier = Modifier.size(48.dp)) { Icon(NytheIcons.Trash, deleteDesc, tint = scheme.error) }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DiagnosticsBottomSheet(
    logs: List<UiDiagnosticLog>,
    logIssuesEnabled: Boolean,
    serverHealthStatus: String = "",
    onCheckServerHealth: (onFinished: () -> Unit) -> Unit = { it() },
    onToggleLogIssues: (Boolean) -> Unit,
    onFetchBounceFile: (String, (String) -> Unit) -> Unit,
    onDeleteAllLogs: () -> Unit,
    onRefreshLogs: () -> Unit,
    onDismiss: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalNytheSemanticColors.current
    val context = LocalContext.current
    var viewingRawBounce by remember { mutableStateOf<String?>(null) }
    var checkingHealth by remember { mutableStateOf(false) }
    val headerRows = remember(logIssuesEnabled, serverHealthStatus) {
        uniffiPresentDiagnosticsHeaderRows(logIssuesEnabled, serverHealthStatus)
    }

    NytheSheetScaffold("Diagnostics & Delivery Logs", onDismiss = onDismiss, trailingHeaderContent = {
        IconButton(
            onClick = {
                Toast.makeText(context, "Refreshing diagnostic logs...", Toast.LENGTH_SHORT).show()
                onRefreshLogs()
            },
            modifier = Modifier.size(48.dp)
        ) { Icon(NytheIcons.Refresh, "Refresh", tint = scheme.onSurfaceVariant) }
    }) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            NytheSettingsGroupCard {
                headerRows.forEachIndexed { idx, row ->
                    if (idx > 0) NytheGroupDivider()
                    val displayRow = if (row.actionKey == "check_health") {
                        row.copy(
                            description = if (checkingHealth) "Checking /livez..." else row.description,
                            trailingBadge = if (checkingHealth) "Checking..." else row.trailingBadge
                        )
                    } else row
                    NytheSchemaRow(
                        displayRow,
                        onSwitchChange = { onToggleLogIssues(it) },
                        onClick = {
                            if (!checkingHealth) {
                                checkingHealth = true
                                onCheckServerHealth { checkingHealth = false }
                            }
                        }
                    )
                }
            }
            if (logs.isNotEmpty()) {
                Button(onClick = onDeleteAllLogs, colors = ButtonDefaults.buttonColors(scheme.error, scheme.onError), shape = RoundedCornerShape(12.dp), modifier = Modifier.fillMaxWidth()) {
                    Icon(NytheIcons.Trash, null, Modifier.size(18.dp)); Spacer(Modifier.width(8.dp)); Text("Delete All Logs")
                }
            }
            if (logs.isEmpty()) {
                EmptyStateBox(NytheIcons.ShieldCheck, "No diagnostic logs found", "There are no recorded delivery failures, bounces, or blocked logs.")
            } else {
                logs.forEach { log ->
                    val card = remember(log) { uniffiPresentDiagnosticCard(log) }
                    NytheCard(radius = 14.dp, spacing = 5.dp, onClick = { onFetchBounceFile(log.id) { viewingRawBounce = it } }) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                                Text(card.logTypeUpper, fontSize = 12.sp, fontWeight = FontWeight.Bold, color = semantics.paused)
                                val (bg, fg) = resolveSchemaToneContainerPair(if (card.isPermanentFailure) "error" else "relay")
                                NythePillBadge(card.classification, bg, fg)
                            }
                            Text(card.formattedDate, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                        }
                        if (card.routeLine.isNotEmpty()) Text(card.routeLine, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = scheme.onSurface)
                        if (log.message.isNotBlank()) Text(log.message, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                        if (card.statusMtaLine.isNotEmpty()) Text(card.statusMtaLine, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant)
                        if (card.guidanceLine.isNotEmpty()) {
                            NytheCard(radius = 8.dp, containerColor = scheme.surfaceContainerHigh, contentPadding = PaddingValues(horizontal = 9.dp, vertical = 6.dp)) {
                                Text(card.guidanceLine, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                            }
                        }
                    }
                }
            }
        }
    }

    viewingRawBounce?.let { raw ->
        val audit = remember(raw) { uniffiAnalyzeBounce("bounced", "", "", "", raw) }
        NytheModernDialog("Raw Bounce Log (Rust RFC-3463)", icon = NytheIcons.Notes, dismissText = "Close", onDismiss = { viewingRawBounce = null }) {
            NytheCard(radius = 10.dp, containerColor = semantics.relayContainer, contentPadding = PaddingValues(10.dp), spacing = 3.dp) {
                Text(uniffiFormatBounceHeadline(audit.classification, audit.enhancedStatus), fontSize = 12.sp, fontWeight = FontWeight.Bold, color = semantics.onRelayContainer)
                Text(audit.recommendedAction, fontSize = 12.sp, color = semantics.onRelayContainer)
            }
            NytheMonoScrollBox(raw)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AnnouncementsBottomSheet(announcements: List<UiAnnouncement>, onDismiss: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    NytheSheetScaffold("Service Announcements", onDismiss = onDismiss) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            if (announcements.isEmpty()) {
                EmptyStateBox(NytheIcons.Megaphone, "No announcements", "Service updates and announcements from your server will appear here.")
            } else {
                announcements.forEach { ann ->
                    NytheCard(contentPadding = PaddingValues(16.dp), spacing = 6.dp) {
                        Text(ann.title, fontWeight = FontWeight.SemiBold, fontSize = 15.sp, color = scheme.onSurface)
                        Text(ann.body, fontSize = 13.sp, color = scheme.onSurfaceVariant)
                        if (ann.link.isNotBlank()) SelectionContainer { Text(ann.link, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.primary) }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TrackersReportBottomSheet(initialUrl: String = "", onDismiss: () -> Unit) {
    val context = LocalContext.current
    val scheme = MaterialTheme.colorScheme
    var inputUrlOrHash by remember(initialUrl) { mutableStateOf(initialUrl) }
    var report by remember { mutableStateOf<TrackersReportResult?>(null) }
    fun decode(raw: String) { report = if (raw.isBlank()) null else NytheRustBridge.decodeTrackersDeepLink(raw) }
    LaunchedEffect(initialUrl) { if (initialUrl.isNotBlank()) decode(initialUrl) }

    NytheSheetScaffold("Trackers Report Inspector", "100% offline Rust decoder — never contacts any server", onDismiss = onDismiss) {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text("Paste a 'View report' link (or #fragment) from any forwarded email.", fontSize = 12.5.sp, color = scheme.onSurfaceVariant)
            NytheInputField(inputUrlOrHash, { inputUrlOrHash = it; decode(it) }, label = "Trackers Report URL or #fragment", placeholder = "https://relay.example/trackers-report#eyJuI...", trailingIcon = {
                Surface(
                    shape = RoundedCornerShape(10.dp),
                    color = scheme.primary.copy(alpha = 0.16f),
                    border = BorderStroke(0.75.dp, scheme.primary.copy(alpha = 0.7f)),
                    modifier = Modifier.padding(end = 6.dp).clip(RoundedCornerShape(10.dp)).clickable {
                        val clip = (context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.trim().orEmpty()
                        if (clip.isNotEmpty()) { inputUrlOrHash = clip; decode(clip) }
                    }
                ) {
                    Text("Paste", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.primary, modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp))
                }
            })
            val res = report
            if (res != null && !res.ok) {
                Text(res.error ?: "Invalid report link or fragment", fontSize = 12.sp, color = scheme.error)
            } else if (res != null && res.ok) {
                val view = remember(res) { uniffiPresentTrackersReportView(res) }
                NytheCard(radius = 14.dp, spacing = 10.dp) {
                    Text(view.headline, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        view.summaryPills.forEach { pill ->
                            val (bg, fg) = resolveSchemaToneContainerPair(pill.tone)
                            NythePillBadge(pill.label, bg, fg)
                        }
                    }
                }
                view.items.forEach { item ->
                    val (bg, fg) = resolveSchemaToneContainerPair(item.tone)
                    NytheCard(radius = 14.dp, spacing = 6.dp) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text(item.title, fontSize = 13.5.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, modifier = Modifier.weight(1f))
                            NythePillBadge(item.badge, bg, fg)
                        }
                        Text(item.metaLine, fontSize = 12.sp, fontWeight = FontWeight.Medium, color = scheme.onSurfaceVariant)
                        if (item.technicalSummary.isNotBlank()) Text(item.technicalSummary, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                    }
                }
            }
        }
    }
}

@Composable
private fun TotpQrCodeView(payload: String, modifier: Modifier = Modifier) {
    val qr = remember(payload) { uniffiQrMatrix(payload) }
    if (qr.ok && qr.rows.isNotEmpty()) {
        Surface(shape = RoundedCornerShape(14.dp), color = Color.White, modifier = modifier) {
            Canvas(Modifier.fillMaxSize().padding(12.dp)) {
                val count = qr.rows.size; val cell = size.width / count.toFloat()
                for (y in 0 until count) {
                    val row = qr.rows[y]
                    for (x in 0 until row.length.coerceAtMost(count)) {
                        if (row[x] == '1') drawRect(Color.Black, Offset(x * cell, y * cell), Size(cell + 0.5f, cell + 0.5f))
                    }
                }
            }
        }
    }
}
