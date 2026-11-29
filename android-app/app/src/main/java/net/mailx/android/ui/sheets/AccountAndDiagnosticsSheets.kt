package net.mailx.android.ui.sheets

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
import androidx.compose.foundation.layout.*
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
import net.mailx.android.core.MailxRustBridge
import net.mailx.android.core.uniffi.TrackersReportResult
import net.mailx.android.core.uniffi.uniffiAnalyzeBounce
import net.mailx.android.core.uniffi.uniffiFormatTotpBackupCodes
import net.mailx.android.core.uniffi.uniffiQrMatrix
import net.mailx.android.core.uniffi.uniffiTotpPreview
import net.mailx.android.ui.components.*
import net.mailx.android.ui.model.*
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.MailxIcons
import java.net.URLEncoder

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AccountBottomSheet(
    userAccount: UiUserAccount,
    accessKeys: List<UiAccessKey>,
    passkeys: List<UiPasskeyCredential> = emptyList(),
    aliasCount: Int,
    onDismiss: () -> Unit,
    onSendAccountOtp: () -> Unit = {},
    onVerifyAccountOtp: (otp: String) -> Unit = {},
    onChangePassword: (oldPassword: String, newPassword: String) -> Unit,
    onChangeEmail: (newEmail: String, currentPassword: String) -> Unit,
    onInitiateTotp: () -> Unit,
    onConfirmTotp: (otp: String) -> Unit,
    onDisableTotp: (otp: String) -> Unit,
    onRegisterPasskey: (Context) -> Unit = {},
    onDeletePasskey: (id: String) -> Unit = {},
    onCreateAccessKey: (name: String, expiresDays: Int?) -> Unit,
    onClearNewAccessKeyToken: () -> Unit,
    onDeleteAccessKey: (id: String) -> Unit,
    onExportAliasesCsv: (onCsvReady: (String) -> Unit) -> Unit,
    onImportAliasesCsv: (csvText: String) -> Unit = {},
    onRequestDeleteAccount: (currentPassword: String) -> Unit = {},
    onConfirmDeleteAccount: (otp: String) -> Unit = {}
) {
    val context = LocalContext.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalMailxSemanticColors.current

    var showChangePassword by remember { mutableStateOf(false) }
    var showChangeEmail by remember { mutableStateOf(false) }
    var showCreateKey by remember { mutableStateOf(false) }
    var deletingAccessKey by remember { mutableStateOf<UiAccessKey?>(null) }
    var deletingPasskey by remember { mutableStateOf<UiPasskeyCredential?>(null) }
    var totpConfirmInput by remember { mutableStateOf("") }
    var accountOtpInput by remember { mutableStateOf("") }
    var showDisableTotp by remember { mutableStateOf(false) }
    var exportedCsv by remember { mutableStateOf<String?>(null) }
    var showImportCsv by remember { mutableStateOf(false) }
    var showDeleteAccount by remember { mutableStateOf(false) }

    val saveBackupTxt = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("text/plain")) { uri: Uri? ->
        if (uri != null && userAccount.totpBackupCodes.isNotBlank()) {
            runCatching {
                val doc = uniffiFormatTotpBackupCodes(userAccount.email, userAccount.totpBackupCodes)
                context.contentResolver.openOutputStream(uri)?.use { it.write(doc.toByteArray(Charsets.UTF_8)) }
            }.onSuccess { Toast.makeText(context, "Backup codes saved as .txt", Toast.LENGTH_SHORT).show() }
                .onFailure { Toast.makeText(context, "Failed to save backup codes", Toast.LENGTH_SHORT).show() }
        }
    }

    MailxSheetScaffold(
        title = "Account & Security",
        subtitle = userAccount.email.ifBlank { "Subscription, 2FA, passkeys & CSV" },
        onDismiss = onDismiss
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            MailxCard(radius = 16.dp, contentPadding = PaddingValues(16.dp), spacing = 7.dp) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("Subscription Status", fontWeight = FontWeight.SemiBold, fontSize = 15.sp, color = scheme.onSurface)
                    MailxPillBadge(userAccount.subStatus.ifBlank { "Active" }, semantics.forwardedContainer, semantics.onForwardedContainer)
                }
                if (userAccount.subActiveUntil.isNotBlank()) {
                    Text("Valid Until: ${formatIsoDateShort(userAccount.subActiveUntil)}", fontSize = 12.5.sp, color = scheme.onSurfaceVariant)
                }
                if (userAccount.email.isNotBlank()) {
                    Text("Primary Email: ${userAccount.email} (${if (userAccount.isActive) "Verified" else "Unverified"})", fontSize = 12.5.sp, color = scheme.onSurface)
                }
                if (userAccount.id.isNotBlank()) {
                    SelectionContainer {
                        Text("Mailx ID: ${userAccount.id}", fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant)
                    }
                }
            }

            if (!userAccount.isActive) {
                MailxCard(containerColor = scheme.errorContainer, borderColor = scheme.error, spacing = 10.dp) {
                    Text("Verify Your Primary Email Address", fontWeight = FontWeight.Bold, fontSize = 14.sp, color = scheme.onErrorContainer)
                    Text("Enter the 6-digit OTP sent to your primary email to activate forwarding:", fontSize = 12.sp, color = scheme.onErrorContainer)
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        MailxInputField(accountOtpInput, { accountOtpInput = it.take(6) }, label = "6-Digit OTP", modifier = Modifier.weight(1f))
                        Button(enabled = accountOtpInput.length == 6, onClick = { onVerifyAccountOtp(accountOtpInput) }) { Text("Verify") }
                    }
                    TextButton(onClick = onSendAccountOtp) { Text("Resend OTP Code") }
                }
            }

            MailxSectionHeader(title = "Security & Credentials")
            MailxSettingsGroupCard {
                MailxSectionRow(
                    title = "Change Primary Email",
                    description = userAccount.email.ifBlank { "Update account email address" },
                    startIcon = MailxIcons.Mail,
                    iconTint = semantics.relay,
                    endIcon = MailxIcons.Edit,
                    grouped = true,
                    onClick = { showChangeEmail = true }
                )
                MailxGroupDivider()
                MailxSectionRow(
                    title = "Change Password",
                    description = "Update your account login password",
                    startIcon = MailxIcons.Lock,
                    iconTint = scheme.secondary,
                    endIcon = MailxIcons.Edit,
                    grouped = true,
                    onClick = { showChangePassword = true }
                )
            }

            MailxCard(radius = 16.dp, spacing = 10.dp) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.weight(1f)) {
                        MailxIconBox(MailxIcons.ShieldCheck, if (userAccount.totpEnabled) semantics.forwarded else scheme.primary)
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                Text("2FA Authenticator", fontWeight = FontWeight.SemiBold, fontSize = 14.5.sp, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                MailxPillBadge("TOTP", scheme.surfaceContainerHigh, scheme.onSurfaceVariant)
                            }
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                                Box(Modifier.size(7.dp).clip(CircleShape).background(if (userAccount.totpEnabled) semantics.forwarded else scheme.outline))
                                Text(if (userAccount.totpEnabled) "Enabled" else "Disabled", fontSize = 12.sp, fontWeight = FontWeight.Medium, color = if (userAccount.totpEnabled) semantics.forwarded else scheme.onSurfaceVariant)
                            }
                        }
                    }
                    if (userAccount.totpEnabled) {
                        OutlinedButton(onClick = { showDisableTotp = true }, shape = RoundedCornerShape(10.dp), border = BorderStroke(0.75.dp, scheme.error), modifier = Modifier.heightIn(min = 36.dp)) {
                            Text("Disable", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.error)
                        }
                    } else {
                        FilledTonalButton(onClick = onInitiateTotp, shape = RoundedCornerShape(10.dp), modifier = Modifier.heightIn(min = 36.dp)) {
                            Text("Enable", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                        }
                    }
                }

                if (userAccount.totpSetupSecret.isNotBlank()) {
                    val qrUri = remember(userAccount.totpSetupUri, userAccount.totpSetupSecret, userAccount.email) {
                        userAccount.totpSetupUri.ifBlank {
                            val label = URLEncoder.encode(userAccount.email.ifBlank { "Mailx" }, "UTF-8")
                            "otpauth://totp/Mailx:$label?secret=${userAccount.totpSetupSecret}&issuer=Mailx"
                        }
                    }
                    HorizontalDivider(color = scheme.outlineVariant.copy(alpha = 0.4f))
                    Text("Scan QR code or copy setup key into your authenticator app:", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                        TotpQrCodeView(payload = qrUri, modifier = Modifier.size(152.dp))
                    }
                    MailxCard(radius = 10.dp, containerColor = scheme.surfaceContainerHigh, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp)) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            SelectionContainer(Modifier.weight(1f)) {
                                Text(userAccount.totpSetupSecret, fontSize = 12.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.primary)
                            }
                            IconButton(onClick = { copyToClipboard(context, "TOTP Secret", userAccount.totpSetupSecret, "TOTP secret copied") }, modifier = Modifier.size(36.dp)) {
                                Icon(MailxIcons.Copy, "Copy Secret Key", modifier = Modifier.size(16.dp))
                            }
                        }
                    }
                    FilledTonalButton(
                        onClick = {
                            runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(qrUri))) }
                                .onFailure { Toast.makeText(context, "No authenticator app found for otpauth:// links", Toast.LENGTH_SHORT).show() }
                        },
                        modifier = Modifier.fillMaxWidth().height(38.dp),
                        shape = RoundedCornerShape(10.dp)
                    ) {
                        Icon(MailxIcons.External, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text("Open in Authenticator App", fontSize = 12.sp)
                    }
                    val totpPreview = remember(userAccount.totpSetupSecret) {
                        uniffiTotpPreview(userAccount.totpSetupSecret, System.currentTimeMillis() / 1000L)
                    }
                    if (totpPreview.valid) {
                        MailxCard(radius = 10.dp, containerColor = semantics.forwardedContainer, borderColor = semantics.forwarded.copy(alpha = 0.35f), contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp)) {
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                Column {
                                    Text("Rust RFC-6238 Live Code (${totpPreview.remainingSecs}s)", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = semantics.onForwardedContainer)
                                    Text(totpPreview.code, fontSize = 16.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, letterSpacing = 2.sp, color = semantics.onForwardedContainer)
                                }
                                FilledTonalButton(onClick = { totpConfirmInput = totpPreview.code }, shape = RoundedCornerShape(8.dp)) {
                                    Text("Fill Code", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                                }
                            }
                        }
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        MailxInputField(totpConfirmInput, { totpConfirmInput = it.take(6) }, label = "6-Digit Code", modifier = Modifier.weight(1f))
                        Button(enabled = totpConfirmInput.length == 6, shape = RoundedCornerShape(11.dp), onClick = { onConfirmTotp(totpConfirmInput) }) { Text("Confirm") }
                    }
                }

                if (userAccount.totpBackupCodes.isNotBlank()) {
                    MailxCard(radius = 12.dp, containerColor = scheme.surfaceContainerHigh, contentPadding = PaddingValues(12.dp)) {
                        Text("Backup Recovery Codes (Save in a secure place):", fontWeight = FontWeight.Bold, fontSize = 12.sp)
                        SelectionContainer { Text(userAccount.totpBackupCodes, fontFamily = FontFamily.Monospace, fontSize = 12.sp, color = scheme.primary) }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            FilledTonalButton(onClick = { copyToClipboard(context, "Mailx 2FA Backup Codes", userAccount.totpBackupCodes, "Backup codes copied") }, modifier = Modifier.weight(1f), shape = RoundedCornerShape(10.dp)) {
                                Icon(MailxIcons.Copy, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text("Copy Codes", fontSize = 12.sp)
                            }
                            Button(onClick = { saveBackupTxt.launch("mailx-2fa-backup-codes.txt") }, modifier = Modifier.weight(1f), shape = RoundedCornerShape(10.dp)) {
                                Icon(MailxIcons.Download, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text("Save .txt", fontSize = 12.sp)
                            }
                        }
                    }
                }
            }

            MailxSectionHeader("Passkeys (WebAuthn)", countBadge = passkeys.size, actionText = "Add Passkey", onActionClick = { onRegisterPasskey(context) })
            if (passkeys.isEmpty()) {
                MailxCard {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        MailxIconBox(MailxIcons.Passkey, scheme.primary)
                        Column(Modifier.weight(1f)) {
                            Text("Passwordless Sign-In", fontWeight = FontWeight.SemiBold, fontSize = 14.sp, color = scheme.onSurface)
                            Text("Register a device passkey via Android Credential Manager for biometric sign-in.", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                        }
                    }
                }
            } else {
                passkeys.forEach { pk ->
                    MailxCard {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            Column(Modifier.weight(1f)) {
                                Text("Passkey Credential", fontWeight = FontWeight.SemiBold, fontSize = 14.sp, color = scheme.onSurface)
                                Text("ID: ${pk.id}", fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant)
                                Text("Created: ${formatIsoDateShort(pk.createdAt)}", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                            }
                            IconButton(onClick = { deletingPasskey = pk }, modifier = Modifier.size(48.dp)) {
                                Icon(MailxIcons.Trash, "Delete Passkey", tint = scheme.error)
                            }
                        }
                    }
                }
            }

            MailxSectionHeader("Access Keys", countBadge = accessKeys.size, actionText = "New Key", onActionClick = { showCreateKey = true })
            if (userAccount.newlyCreatedAccessKeyToken.isNotBlank()) {
                MailxCard(containerColor = scheme.primaryContainer, borderColor = scheme.primary.copy(alpha = 0.4f)) {
                    Text("New Access Key (Shown only once):", fontWeight = FontWeight.Bold, fontSize = 13.sp, color = scheme.onPrimaryContainer)
                    SelectionContainer { Text(userAccount.newlyCreatedAccessKeyToken, fontFamily = FontFamily.Monospace, fontSize = 12.sp, color = scheme.onPrimaryContainer) }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Button(onClick = { copyToClipboard(context, "Mailx Access Key", userAccount.newlyCreatedAccessKeyToken, "Access key copied") }, shape = RoundedCornerShape(10.dp)) { Text("Copy Key") }
                        TextButton(onClick = onClearNewAccessKeyToken) { Text("Hide") }
                    }
                }
            }
            accessKeys.forEach { keyItem ->
                MailxCard {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                        Column(Modifier.weight(1f)) {
                            Text(keyItem.name, fontWeight = FontWeight.SemiBold, fontSize = 14.5.sp, color = scheme.onSurface)
                            Text("ID: ${keyItem.id}", fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant)
                            Text(
                                if (keyItem.expiresAt.isNotBlank()) "Expires: ${formatIsoDateShort(keyItem.expiresAt)}"
                                else "No expiration · Created: ${formatIsoDateShort(keyItem.createdAt)}",
                                fontSize = 12.sp, color = scheme.onSurfaceVariant
                            )
                        }
                        IconButton(onClick = { deletingAccessKey = keyItem }, modifier = Modifier.size(48.dp)) {
                            Icon(MailxIcons.Trash, "Delete Key", tint = scheme.error)
                        }
                    }
                }
            }

            MailxSectionHeader(title = "Alias CSV Import & Export")
            MailxSettingsGroupCard {
                MailxSectionRow("Export All Aliases as CSV", "Export $aliasCount aliases with status, recipients, and notes", startIcon = MailxIcons.Download, iconTint = semantics.forwarded, endIcon = MailxIcons.ChevronRight, grouped = true, onClick = { onExportAliasesCsv { exportedCsv = it } })
                MailxGroupDivider()
                MailxSectionRow("Import Aliases from CSV", "Import CSV rows (alias,description,enabled,recipients)", startIcon = MailxIcons.Upload, iconTint = semantics.relay, endIcon = MailxIcons.ChevronRight, grouped = true, onClick = { showImportCsv = true })
            }

            MailxSectionHeader(title = "Danger Zone")
            MailxSectionRow("Delete Account Permanently", "Permanently delete your Mailx account and all aliases", startIcon = MailxIcons.Trash, accentColor = scheme.error, onClick = { showDeleteAccount = true })
        }
    }

    if (showChangePassword) {
        var oldPw by remember { mutableStateOf("") }
        var newPw by remember { mutableStateOf("") }
        MailxModernDialog("Change Password", "Enter your current password and choose a strong new password (12+ characters).", icon = MailxIcons.Lock, confirmText = "Update Password", confirmEnabled = oldPw.isNotEmpty() && newPw.length >= 8, onConfirm = { showChangePassword = false; onChangePassword(oldPw, newPw) }, onDismiss = { showChangePassword = false }) {
            MailxInputField(oldPw, { oldPw = it }, label = "Current Password", isPassword = true)
            MailxInputField(newPw, { newPw = it }, label = "New Password (12+ chars)", isPassword = true)
        }
    }

    if (showChangeEmail) {
        var newEm by remember { mutableStateOf(userAccount.email) }
        var curPw by remember { mutableStateOf("") }
        MailxModernDialog("Change Primary Email", if (userAccount.hasPassword) "Update your primary account email address." else "Verify with your Passkey if step-up auth is required.", icon = MailxIcons.Mail, confirmText = "Update", confirmEnabled = "@" in newEm, onConfirm = { showChangeEmail = false; onChangeEmail(newEm, curPw) }, onDismiss = { showChangeEmail = false }) {
            MailxInputField(newEm, { newEm = it }, label = "New Email Address")
            if (userAccount.hasPassword) MailxInputField(curPw, { curPw = it }, label = "Current Password (optional if Passkey verified)", isPassword = true)
        }
    }

    if (showCreateKey) {
        val expiryOptions = remember { listOf(7 to "1 week", 30 to "1 month", 90 to "3 months", 180 to "6 months", 365 to "1 year") }
        var keyName by remember { mutableStateOf("") }
        var nameError by remember { mutableStateOf(false) }
        var selectedExpiryDays by remember { mutableIntStateOf(365) }
        var showExpiryPicker by remember { mutableStateOf(false) }
        val selectedLabel = expiryOptions.firstOrNull { it.first == selectedExpiryDays }?.second ?: "1 year"

        MailxModernDialog("New Access Key", "Create a scoped API Access Key for your account.", icon = MailxIcons.KeyRound, confirmText = "Create Access Key", onConfirm = {
            if (keyName.trim().isEmpty()) nameError = true else { showCreateKey = false; onCreateAccessKey(keyName.trim(), selectedExpiryDays) }
        }, onDismiss = { showCreateKey = false }) {
            MailxInputField(keyName, { keyName = it; if (it.isNotBlank()) nameError = false }, label = "Key Name", placeholder = "e.g. Android Phone, CLI", isError = nameError)
            if (nameError) Text("Key name is required", fontSize = 12.sp, color = scheme.error)
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                expiryOptions.forEach { (days, label) ->
                    FilterChip(selected = selectedExpiryDays == days, onClick = { selectedExpiryDays = days }, shape = RoundedCornerShape(9.dp), label = { Text(label, fontSize = 12.sp) })
                }
            }
            MailxPickerRow("Selected duration: $selectedLabel", onClick = { showExpiryPicker = true })
        }
        if (showExpiryPicker) {
            MailxOptionPickerDialog("Key Expiration", "Access Keys automatically expire after the selected period.", expiryOptions, selectedExpiryDays, onSelect = { selectedExpiryDays = it; showExpiryPicker = false }, onDismiss = { showExpiryPicker = false })
        }
    }

    deletingAccessKey?.let { keyToDelete ->
        MailxModernDialog("Delete Access Key", "Delete \"${keyToDelete.name.ifBlank { keyToDelete.id }}\"? Active sessions using this key will stop immediately.", icon = MailxIcons.Trash2, iconTint = scheme.error, confirmText = "Delete", isDestructive = true, onConfirm = { val id = keyToDelete.id; deletingAccessKey = null; onDeleteAccessKey(id) }, onDismiss = { deletingAccessKey = null }) {}
    }
    deletingPasskey?.let { pk ->
        MailxModernDialog("Delete Passkey", "Remove passkey credential (${pk.id}) from your account?", icon = MailxIcons.Trash2, iconTint = scheme.error, confirmText = "Delete", isDestructive = true, onConfirm = { val id = pk.id; deletingPasskey = null; onDeletePasskey(id) }, onDismiss = { deletingPasskey = null }) {}
    }
    if (showDisableTotp) {
        var otp by remember { mutableStateOf("") }
        MailxModernDialog("Disable 2FA", "Enter your current 6-digit authenticator code to disable TOTP.", icon = MailxIcons.ShieldCheck, iconTint = scheme.error, confirmText = "Disable", confirmEnabled = otp.length == 6, isDestructive = true, onConfirm = { showDisableTotp = false; onDisableTotp(otp) }, onDismiss = { showDisableTotp = false }) {
            MailxInputField(otp, { otp = it.take(6) }, label = "6-Digit 2FA Code")
        }
    }
    exportedCsv?.let { csv ->
        MailxModernDialog("Aliases CSV Export", "Copy your exported aliases CSV below:", icon = MailxIcons.Download, confirmText = "Copy CSV", onConfirm = { copyToClipboard(context, "Mailx Aliases CSV", csv, "CSV copied"); exportedCsv = null }, dismissText = "Close", onDismiss = { exportedCsv = null }) {
            MailxMonoScrollBox(csv)
        }
    }
    if (showImportCsv) {
        var csvInput by remember { mutableStateOf("") }
        MailxModernDialog("Import Aliases from CSV", "Paste CSV lines: alias,description,enabled,recipients", icon = MailxIcons.Upload, confirmText = "Import", confirmEnabled = csvInput.isNotBlank(), onConfirm = { val c = csvInput; showImportCsv = false; onImportAliasesCsv(c) }, onDismiss = { showImportCsv = false }) {
            MailxInputField(csvInput, { csvInput = it }, placeholder = "alias,description,enabled,recipients\nshop@mydomain.com,Shopping,true,me@proton.me", singleLine = false, minLines = 5, maxLines = 9)
        }
    }
    if (showDeleteAccount) {
        var stepPw by remember { mutableStateOf("") }
        var confirmCode by remember { mutableStateOf("") }
        val expected = userAccount.deleteAccountOtp
        MailxModernDialog("Delete Account", "WARNING: Permanently deletes your account and all aliases.", icon = MailxIcons.Trash, iconTint = scheme.error, confirmText = if (expected.isBlank()) "Request Code" else "Permanently Delete", confirmEnabled = if (expected.isBlank()) (!userAccount.hasPassword || stepPw.isNotEmpty()) else confirmCode.trim().length == 8, isDestructive = true, onConfirm = {
            if (expected.isBlank()) onRequestDeleteAccount(stepPw) else { showDeleteAccount = false; onConfirmDeleteAccount(confirmCode.trim()) }
        }, onDismiss = { showDeleteAccount = false }) {
            if (expected.isBlank()) {
                if (userAccount.hasPassword) MailxInputField(stepPw, { stepPw = it }, label = "Enter Current Password", isPassword = true)
                else Text("Tap Request Code to verify via Passkey and generate a confirmation code.", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
            } else {
                Text("Enter confirmation code: $expected", fontSize = 13.sp, fontWeight = FontWeight.Bold, color = scheme.error)
                MailxInputField(confirmCode, { confirmCode = it.take(8) }, label = "8-Symbol Confirmation Code")
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DiagnosticsBottomSheet(
    logs: List<UiDiagnosticLog>,
    logIssuesEnabled: Boolean,
    serverHealthStatus: String = "",
    onCheckServerHealth: () -> Unit = {},
    onToggleLogIssues: (Boolean) -> Unit,
    onFetchBounceFile: (logId: String, onLoaded: (String) -> Unit) -> Unit,
    onDeleteAllLogs: () -> Unit,
    onRefreshLogs: () -> Unit,
    onDismiss: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalMailxSemanticColors.current
    var viewingRawBounce by remember { mutableStateOf<String?>(null) }

    MailxSheetScaffold(
        title = "Diagnostics & Delivery Logs",
        onDismiss = onDismiss,
        trailingHeaderContent = {
            IconButton(onClick = onRefreshLogs, modifier = Modifier.size(48.dp)) {
                Icon(MailxIcons.Refresh, "Refresh", tint = scheme.onSurfaceVariant)
            }
        }
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            MailxSettingsGroupCard {
                MailxSectionRow("Server Health Check (/livez & /readyz)", serverHealthStatus.ifBlank { "Tap to verify live API connectivity" }, startIcon = MailxIcons.Server, iconTint = semantics.relay, grouped = true, onClick = onCheckServerHealth)
                MailxGroupDivider()
                MailxSectionRow("Enable Diagnostics Logging", "Record delivery errors, bounces, and rule-blocked emails", startIcon = MailxIcons.Bug, iconTint = semantics.paused, showSwitch = true, switchChecked = logIssuesEnabled, onSwitchChange = onToggleLogIssues, grouped = true)
            }

            if (logs.isNotEmpty()) {
                Button(onClick = onDeleteAllLogs, colors = ButtonDefaults.buttonColors(containerColor = scheme.error, contentColor = scheme.onError), shape = RoundedCornerShape(12.dp), modifier = Modifier.fillMaxWidth()) {
                    Icon(MailxIcons.Trash, null, Modifier.size(18.dp)); Spacer(Modifier.width(8.dp)); Text("Delete All Logs")
                }
            }

            if (logs.isEmpty()) {
                EmptyStateBox(MailxIcons.ShieldCheck, "No diagnostic logs found", "There are no recorded delivery failures, bounces, or blocked logs.")
            } else {
                logs.forEach { log ->
                    val bounce = remember(log.id, log.status, log.message, log.remoteMta) {
                        uniffiAnalyzeBounce(log.logType, log.status, log.message, log.remoteMta, "")
                    }
                    MailxCard(radius = 14.dp, spacing = 5.dp, onClick = { onFetchBounceFile(log.id) { viewingRawBounce = it } }) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                                Text(log.logType.uppercase(), fontSize = 12.sp, fontWeight = FontWeight.Bold, color = semantics.paused)
                                MailxPillBadge(
                                    bounce.classification.ifBlank { "Diagnostic" },
                                    if (bounce.isPermanentFailure) scheme.errorContainer else semantics.relayContainer,
                                    if (bounce.isPermanentFailure) scheme.onErrorContainer else semantics.onRelayContainer
                                )
                            }
                            Text(formatIsoDateShort(log.attemptedAt.ifBlank { log.createdAt }), fontSize = 12.sp, color = scheme.onSurfaceVariant)
                        }
                        if (log.from.isNotBlank() || log.destination.isNotBlank()) {
                            Text("${log.from} → ${log.destination}", fontSize = 13.sp, fontWeight = FontWeight.Medium, color = scheme.onSurface)
                        }
                        if (log.message.isNotBlank()) Text(log.message, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                        if (log.remoteMta.isNotBlank() || log.status.isNotBlank()) {
                            Text("Status: ${log.status} · MTA: ${log.remoteMta}", fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant)
                        }
                        if (bounce.recommendedAction.isNotBlank()) {
                            val prefix = bounce.enhancedStatus.takeIf { it.isNotBlank() }?.let { "RFC-3463 [$it]: " }.orEmpty()
                            MailxCard(radius = 8.dp, containerColor = scheme.surfaceContainerHigh, contentPadding = PaddingValues(horizontal = 9.dp, vertical = 6.dp)) {
                                Text("$prefix${bounce.recommendedAction}", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                            }
                        }
                    }
                }
            }
        }
    }

    viewingRawBounce?.let { raw ->
        val audit = remember(raw) { uniffiAnalyzeBounce("bounced", "", "", "", raw) }
        MailxModernDialog("Raw Bounce Log (Rust RFC-3463)", icon = MailxIcons.Notes, dismissText = "Close", onDismiss = { viewingRawBounce = null }) {
            MailxCard(radius = 10.dp, containerColor = semantics.relayContainer, contentPadding = PaddingValues(10.dp), spacing = 3.dp) {
                Text("${audit.classification} · ${audit.enhancedStatus.ifBlank { "SMTP" }}", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = semantics.onRelayContainer)
                Text(audit.recommendedAction, fontSize = 12.sp, color = semantics.onRelayContainer)
            }
            MailxMonoScrollBox(raw)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AnnouncementsBottomSheet(announcements: List<UiAnnouncement>, onDismiss: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    MailxSheetScaffold(title = "Service Announcements", onDismiss = onDismiss) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            if (announcements.isEmpty()) {
                EmptyStateBox(MailxIcons.Megaphone, "No announcements", "Service updates and announcements from Mailx will appear here.")
            } else {
                announcements.forEach { ann ->
                    MailxCard(contentPadding = PaddingValues(16.dp), spacing = 6.dp) {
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
    val semantics = LocalMailxSemanticColors.current

    var inputUrlOrHash by remember(initialUrl) { mutableStateOf(initialUrl) }
    var report by remember { mutableStateOf<TrackersReportResult?>(null) }

    fun decode(raw: String) {
        report = if (raw.isBlank()) null else MailxRustBridge.decodeTrackersDeepLink(raw)
    }

    LaunchedEffect(initialUrl) { if (initialUrl.isNotBlank()) decode(initialUrl) }

    MailxSheetScaffold(title = "Trackers Report Inspector", subtitle = "100% offline Rust decoder — never contacts any server", onDismiss = onDismiss) {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text("Paste a 'View report' link (or #fragment) from any forwarded email.", fontSize = 12.5.sp, color = scheme.onSurfaceVariant)
            MailxInputField(
                value = inputUrlOrHash,
                onValueChange = { inputUrlOrHash = it; decode(it) },
                label = "Trackers Report URL or #fragment",
                placeholder = "https://mailx.net/trackers-report#eyJuI...",
                trailingIcon = {
                    IconButton(onClick = {
                        val cb = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        val clip = cb.primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.trim().orEmpty()
                        if (clip.isNotEmpty()) { inputUrlOrHash = clip; decode(clip) }
                    }, modifier = Modifier.size(48.dp)) { Icon(MailxIcons.Paste, "Paste") }
                }
            )
            val res = report
            if (res != null && !res.ok) {
                Text(res.error ?: "Invalid report link or fragment", fontSize = 12.sp, color = scheme.error)
            } else if (res != null && res.ok) {
                MailxCard(radius = 14.dp, spacing = 10.dp) {
                    Text("Mailx removed ${res.total} ${if (res.total == 1u) "tracker" else "trackers"} before forwarding.", fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        MailxPillBadge("${res.highSeverityCount} High Severity", scheme.errorContainer, scheme.onErrorContainer)
                        MailxPillBadge("${res.pixelBeaconCount} Pixel Beacons", semantics.pausedContainer, semantics.onPausedContainer)
                        MailxPillBadge("${res.linkRedirectCount} Redirects", semantics.relayContainer, semantics.onRelayContainer)
                    }
                }
                res.findings.forEachIndexed { idx, t ->
                    val (bg, fg) = when (t.severity.lowercase()) {
                        "high" -> scheme.errorContainer to scheme.onErrorContainer
                        "medium" -> semantics.pausedContainer to semantics.onPausedContainer
                        else -> semantics.relayContainer to semantics.onRelayContainer
                    }
                    MailxCard(radius = 14.dp, spacing = 6.dp) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text("${idx + 1}. ${t.domain}", fontSize = 13.5.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, modifier = Modifier.weight(1f))
                            MailxPillBadge("${t.severity.uppercase()} · ${t.vendorName}", bg, fg)
                        }
                        Text("Element: ${t.elementLabel} · Reason: ${t.reasonLabel} · ${t.category}", fontSize = 12.sp, fontWeight = FontWeight.Medium, color = scheme.onSurfaceVariant)
                        if (t.technicalSummary.isNotBlank()) Text(t.technicalSummary, fontSize = 12.sp, color = scheme.onSurfaceVariant)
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
                val count = qr.rows.size
                val cell = size.width / count.toFloat()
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
