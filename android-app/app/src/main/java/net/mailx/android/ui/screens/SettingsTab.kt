package net.mailx.android.ui.screens

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.view.autofill.AutofillManager
import android.widget.Toast
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.ui.components.MailxGroupDivider
import net.mailx.android.ui.components.MailxModernDialog
import net.mailx.android.ui.components.MailxOptionPickerDialog
import net.mailx.android.ui.components.MailxPrimaryButton
import net.mailx.android.ui.components.MailxSectionHeader
import net.mailx.android.ui.components.MailxSectionRow
import net.mailx.android.ui.components.MailxSegmentedControl
import net.mailx.android.ui.components.MailxSettingsGroupCard
import net.mailx.android.ui.components.MailxSheetScaffold
import net.mailx.android.ui.components.MailxTonalButton
import net.mailx.android.ui.components.mailxTextFieldColors
import net.mailx.android.ui.model.DefaultsUiState
import net.mailx.android.ui.model.MailxRuleCatalog
import net.mailx.android.ui.model.ThemeUiState
import net.mailx.android.ui.model.formatAliasTypeLabel
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.MailxAccentPalette
import net.mailx.android.ui.theme.MailxIcons

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SettingsTab(
    baseUrl: String,
    isWebSession: Boolean = true,
    defaultsState: DefaultsUiState,
    themeState: ThemeUiState,
    onUpdateDefaultDomain: (String) -> Unit,
    onUpdateDefaultRecipient: (String) -> Unit = {},
    onUpdateDefaultFormat: (String) -> Unit,
    onUpdateDefaultFromName: (String) -> Unit = {},
    onUpdateIncludeMailxHeader: (Boolean) -> Unit = {},
    onUpdateBlockTrackers: (Boolean) -> Unit = {},
    onUpdateUnsubscribeBehaviour: (Int) -> Unit = {},
    onUpdateLogIssues: (Boolean) -> Unit = {},
    onUpdateDarkModeMode: (Int) -> Unit = {},
    onToggleDynamicColor: (Boolean) -> Unit,
    onToggleAmoledDark: (Boolean) -> Unit,
    onUpdateAccentPalette: (MailxAccentPalette) -> Unit = {},
    onToggleExpressiveMotion: (Boolean) -> Unit = {},
    onToggleReducedMotion: (Boolean) -> Unit = {},
    onSyncDefaults: () -> Unit,
    onOpenReverseAliasTool: () -> Unit,
    onOpenTrackersReportSheet: () -> Unit = {},
    onOpenDiagnosticsSheet: () -> Unit = {},
    onOpenAccountSheet: () -> Unit = {},
    onOpenAnnouncementsSheet: () -> Unit = {},
    biometricEnabled: Boolean = false,
    onToggleBiometric: (Boolean) -> Unit = {},
    aliasSearchEnabled: Boolean = false,
    onToggleAliasSearch: (Boolean) -> Unit = {},
    onOpenBackupDialog: () -> Unit = {},
    onRequestLogout: () -> Unit
) {
    val context = LocalContext.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalMailxSemanticColors.current

    var showDomainDialog by remember { mutableStateOf(false) }
    var showRecipientDialog by remember { mutableStateOf(false) }
    var showFormatDialog by remember { mutableStateOf(false) }
    var showFromNameDialog by remember { mutableStateOf(false) }
    var showUnsubscribeDialog by remember { mutableStateOf(false) }

    val autofillEnabled = remember(context) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            runCatching {
                context.getSystemService(AutofillManager::class.java)?.hasEnabledAutofillServices() == true
            }.getOrDefault(false)
        } else {
            false
        }
    }

    val darkModeLabel = when (themeState.darkModeMode) {
        1 -> "Dark"
        0 -> "Light"
        else -> "System"
    }

    val motionModeLabel = when {
        themeState.reducedMotionEnabled -> "Reduced"
        themeState.expressiveMotionEnabled -> "Spring"
        else -> "Standard"
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 40.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        item(key = "header_appearance") {
            MailxSectionHeader(title = "Appearance & Display")
        }

        item(key = "group_appearance") {
            val colorModes = listOf(1 to "Dark", -1 to "System", 0 to "Light")
            val selectedColorIdx = colorModes.indexOfFirst { it.first == themeState.darkModeMode }.coerceAtLeast(0)
            val palettes = MailxAccentPalette.entries
            val selectedAccentIdx = palettes.indexOf(themeState.accentPalette).coerceAtLeast(0)

            MailxSettingsGroupCard {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 14.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            text = "Color Mode",
                            style = MaterialTheme.typography.titleSmall,
                            fontWeight = FontWeight.SemiBold,
                            color = scheme.onSurface
                        )
                        Text(
                            text = "$darkModeLabel · $motionModeLabel",
                            style = MaterialTheme.typography.bodySmall,
                            color = scheme.onSurfaceVariant
                        )
                    }
                    MailxSegmentedControl(
                        options = colorModes.map { it.second },
                        selectedIndex = selectedColorIdx,
                        onSelect = { idx -> onUpdateDarkModeMode(colorModes[idx].first) },
                        compact = true
                    )
                }

                MailxGroupDivider(startIndent = false)

                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 14.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            text = "Accent Palette",
                            style = MaterialTheme.typography.titleSmall,
                            fontWeight = FontWeight.SemiBold,
                            color = scheme.onSurface
                        )
                        Text(
                            text = if (themeState.dynamicColorEnabled && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                                "Dynamic Override"
                            } else {
                                themeState.accentPalette.label
                            },
                            style = MaterialTheme.typography.bodySmall,
                            color = scheme.onSurfaceVariant
                        )
                    }
                    MailxSegmentedControl(
                        options = listOf("Monochrome", "Cobalt", "Copper"),
                        selectedIndex = selectedAccentIdx,
                        onSelect = { idx ->
                            if (themeState.dynamicColorEnabled) {
                                onToggleDynamicColor(false)
                            }
                            onUpdateAccentPalette(palettes[idx])
                        },
                        compact = true
                    )
                }

                MailxGroupDivider(startIndent = false)
                MailxSectionRow(
                    title = "Pure Black Surface (AMOLED)",
                    description = "True #000000 OLED background with matte carbon cards",
                    startIcon = MailxIcons.Contrast,
                    showSwitch = true,
                    switchChecked = themeState.amoledDarkEnabled,
                    onSwitchChange = onToggleAmoledDark,
                    grouped = true
                )

                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                    MailxGroupDivider()
                    MailxSectionRow(
                        title = "Dynamic Wallpaper Accents",
                        description = "Adapt primary accent to Android wallpaper while keeping Carbon Slate surfaces",
                        startIcon = MailxIcons.Palette,
                        showSwitch = true,
                        switchChecked = themeState.dynamicColorEnabled,
                        onSwitchChange = onToggleDynamicColor,
                        grouped = true
                    )
                }

                MailxGroupDivider()
                MailxSectionRow(
                    title = "Expressive Spring Motion",
                    description = "Optional spring physics across sheets and navigation",
                    startIcon = MailxIcons.Sparkles,
                    showSwitch = true,
                    enabled = !themeState.reducedMotionEnabled,
                    switchChecked = themeState.expressiveMotionEnabled && !themeState.reducedMotionEnabled,
                    onSwitchChange = onToggleExpressiveMotion,
                    grouped = true
                )

                MailxGroupDivider()
                MailxSectionRow(
                    title = "Reduced Motion",
                    description = "Disable non-essential animations and transitions",
                    startIcon = MailxIcons.MotionOff,
                    showSwitch = true,
                    switchChecked = themeState.reducedMotionEnabled,
                    onSwitchChange = onToggleReducedMotion,
                    grouped = true
                )
            }
        }

        item(key = "header_privacy_tools") {
            MailxSectionHeader(
                title = "Relay & Android Tools",
                modifier = Modifier.padding(top = 4.dp)
            )
        }

        item(key = "group_privacy_tools") {
            MailxSettingsGroupCard {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    MailxSectionRow(
                        title = "Android Autofill Service",
                        description = "Fill or create Mailx aliases directly inside email fields in browsers & apps",
                        startIcon = MailxIcons.Autofill,
                        iconTint = if (autofillEnabled) semantics.forwarded else scheme.primary,
                        trailingBadge = if (autofillEnabled) "Active" else "Setup",
                        endIcon = MailxIcons.ChevronRight,
                        grouped = true,
                        onClick = {
                            runCatching {
                                val intent = Intent(Settings.ACTION_REQUEST_SET_AUTOFILL_SERVICE).apply {
                                    data = Uri.parse("package:${context.packageName}")
                                }
                                context.startActivity(intent)
                            }.onFailure {
                                Toast.makeText(
                                    context,
                                    "Open Android Settings → Passwords & Autofill to enable Mailx",
                                    Toast.LENGTH_LONG
                                ).show()
                            }
                        }
                    )
                    MailxGroupDivider()
                }
                MailxSectionRow(
                    title = "Send via Reverse Alias",
                    description = "Generate outbound relay addresses for any recipient",
                    startIcon = MailxIcons.Send,
                    iconTint = semantics.relay,
                    endIcon = MailxIcons.ChevronRight,
                    grouped = true,
                    onClick = onOpenReverseAliasTool
                )
                MailxGroupDivider()
                MailxSectionRow(
                    title = "Trackers Report Decoder",
                    description = "Decode removed email tracker fragments locally in Rust",
                    startIcon = MailxIcons.ShieldCheck,
                    iconTint = semantics.forwarded,
                    endIcon = MailxIcons.ChevronRight,
                    grouped = true,
                    onClick = onOpenTrackersReportSheet
                )
            }
        }

        item(key = "header_defaults") {
            MailxSectionHeader(
                title = "Server Forwarding Defaults",
                actionText = if (isWebSession) "Sync" else null,
                onActionClick = if (isWebSession) onSyncDefaults else null,
                modifier = Modifier.padding(top = 4.dp)
            )
        }

        item(key = "group_forwarding_defaults") {
            MailxSettingsGroupCard {
                if (!isWebSession) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(8.dp)
                                .clip(CircleShape)
                                .background(semantics.paused)
                        )
                        Text(
                            text = "Access Key Lite session: server-side defaults require an Email/Passkey web session.",
                            style = MaterialTheme.typography.bodySmall,
                            color = scheme.onSurfaceVariant
                        )
                    }
                    MailxGroupDivider(startIndent = false)
                }

                MailxSectionRow(
                    title = "Default Domain",
                    description = "Primary domain used when creating new aliases",
                    startIcon = MailxIcons.Globe,
                    iconTint = semantics.relay,
                    trailingBadge = "@${defaultsState.defaultDomain}",
                    endIcon = if (isWebSession) MailxIcons.Edit3 else MailxIcons.Lock,
                    enabled = isWebSession,
                    grouped = true,
                    onClick = if (isWebSession) ({ showDomainDialog = true }) else null
                )

                MailxGroupDivider()
                MailxSectionRow(
                    title = "Default Recipient",
                    description = defaultsState.defaultRecipient.ifBlank { "Select default forwarding recipient" },
                    startIcon = MailxIcons.Inbox,
                    iconTint = semantics.forwarded,
                    endIcon = if (isWebSession) MailxIcons.Edit3 else MailxIcons.Lock,
                    enabled = isWebSession,
                    grouped = true,
                    onClick = if (isWebSession) ({ showRecipientDialog = true }) else null
                )

                MailxGroupDivider()
                MailxSectionRow(
                    title = "Default Alias Format",
                    description = formatAliasTypeLabel(defaultsState.defaultFormat),
                    startIcon = MailxIcons.AtSign,
                    iconTint = scheme.secondary,
                    trailingBadge = defaultsState.defaultFormat.uppercase(),
                    endIcon = if (isWebSession) MailxIcons.Edit3 else MailxIcons.Lock,
                    enabled = isWebSession,
                    grouped = true,
                    onClick = if (isWebSession) ({ showFormatDialog = true }) else null
                )

                MailxGroupDivider()
                MailxSectionRow(
                    title = "Default Sender Name",
                    description = defaultsState.defaultFromName.ifBlank {
                        "Uses the alias address when left blank"
                    },
                    startIcon = MailxIcons.User,
                    iconTint = semantics.relay,
                    endIcon = if (isWebSession) MailxIcons.Edit3 else MailxIcons.Lock,
                    enabled = isWebSession,
                    grouped = true,
                    onClick = if (isWebSession) ({ showFromNameDialog = true }) else null
                )

                MailxGroupDivider()
                val includeHeader = !defaultsState.removeHeader
                MailxSectionRow(
                    title = "Include Relay Banner Header",
                    description = "Show 'Sent to <alias> from <sender>' header in forwarded emails",
                    startIcon = MailxIcons.Mail,
                    iconTint = semantics.relay,
                    showSwitch = true,
                    enabled = isWebSession,
                    switchChecked = includeHeader,
                    onSwitchChange = onUpdateIncludeMailxHeader,
                    grouped = true
                )

                MailxGroupDivider()
                MailxSectionRow(
                    title = "Strip Spy Pixels & Trackers",
                    description = "Automatically remove tracking pixels and spy links before forwarding",
                    startIcon = MailxIcons.ShieldCheck,
                    iconTint = semantics.forwarded,
                    showSwitch = true,
                    enabled = isWebSession,
                    switchChecked = defaultsState.blockTrackers,
                    onSwitchChange = onUpdateBlockTrackers,
                    grouped = true
                )

                MailxGroupDivider()
                MailxSectionRow(
                    title = "List-Unsubscribe Action",
                    description = MailxRuleCatalog.unsubscribeLabel(defaultsState.unsubscribeBehaviour),
                    startIcon = MailxIcons.Ban,
                    iconTint = semantics.paused,
                    endIcon = if (isWebSession) MailxIcons.Edit3 else MailxIcons.Lock,
                    enabled = isWebSession,
                    grouped = true,
                    onClick = if (isWebSession) ({ showUnsubscribeDialog = true }) else null
                )
            }
        }

        item(key = "header_diagnostics") {
            MailxSectionHeader(
                title = "Diagnostics & Delivery Logs",
                modifier = Modifier.padding(top = 4.dp)
            )
        }

        item(key = "group_diagnostics") {
            MailxSettingsGroupCard {
                MailxSectionRow(
                    title = "Diagnostic Issue Logging",
                    description = if (isWebSession) {
                        "Record delivery errors, bounces, and rule blocks"
                    } else {
                        "Requires Email or Passkey web session"
                    },
                    startIcon = MailxIcons.Bug,
                    iconTint = semantics.paused,
                    showSwitch = true,
                    enabled = isWebSession,
                    switchChecked = defaultsState.logIssues,
                    onSwitchChange = onUpdateLogIssues,
                    grouped = true
                )
                MailxGroupDivider()
                MailxSectionRow(
                    title = "Inspect Delivery & Bounce Logs",
                    description = if (isWebSession) {
                        "View MTA delivery logs, raw bounce files & server health"
                    } else {
                        "Requires Email or Passkey web session"
                    },
                    startIcon = MailxIcons.Notes,
                    iconTint = semantics.relay,
                    endIcon = if (isWebSession) MailxIcons.ChevronRight else MailxIcons.Lock,
                    enabled = isWebSession,
                    grouped = true,
                    onClick = if (isWebSession) onOpenDiagnosticsSheet else null
                )
            }
        }

        item(key = "header_manage_data") {
            MailxSectionHeader(
                title = "Account, Security & Backup",
                modifier = Modifier.padding(top = 4.dp)
            )
        }

        item(key = "group_account_security") {
            MailxSettingsGroupCard {
                MailxSectionRow(
                    title = "Account, 2FA, Passkeys & CSV",
                    description = if (isWebSession) {
                        "Manage TOTP, passkeys, API access keys, and CSV import/export"
                    } else {
                        "Requires Email or Passkey web session"
                    },
                    startIcon = MailxIcons.UserCog,
                    iconTint = scheme.secondary,
                    endIcon = if (isWebSession) MailxIcons.ChevronRight else MailxIcons.Lock,
                    enabled = isWebSession,
                    grouped = true,
                    onClick = if (isWebSession) onOpenAccountSheet else null
                )
                MailxGroupDivider()
                MailxSectionRow(
                    title = "App Lock",
                    description = "Require biometrics or device screen lock when reopening Mailx",
                    startIcon = MailxIcons.Lock,
                    showSwitch = true,
                    switchChecked = biometricEnabled,
                    onSwitchChange = onToggleBiometric,
                    grouped = true
                )
                MailxGroupDivider()
                MailxSectionRow(
                    title = "Alias System Search & Shortcuts",
                    description = "Optional: exposes alias addresses to device search and launcher",
                    startIcon = MailxIcons.Search,
                    showSwitch = true,
                    switchChecked = aliasSearchEnabled,
                    onSwitchChange = onToggleAliasSearch,
                    grouped = true
                )
                MailxGroupDivider()
                MailxSectionRow(
                    title = "Encrypted Settings Backup",
                    description = "Export or restore a password-protected local backup",
                    startIcon = MailxIcons.ShieldCheck,
                    endIcon = MailxIcons.ChevronRight,
                    grouped = true,
                    onClick = onOpenBackupDialog
                )
                MailxGroupDivider()
                MailxSectionRow(
                    title = "Service Announcements",
                    description = "Instance updates and operational notices",
                    startIcon = MailxIcons.Megaphone,
                    iconTint = semantics.relay,
                    endIcon = MailxIcons.ChevronRight,
                    grouped = true,
                    onClick = onOpenAnnouncementsSheet
                )
            }
        }

        item(key = "section_reset_logout") {
            MailxSectionRow(
                title = "Sign Out & Clear Cache",
                description = "Wipe encrypted credentials and local cache from this device",
                startIcon = MailxIcons.LogOut,
                accentColor = scheme.error,
                onClick = onRequestLogout,
                modifier = Modifier.padding(top = 2.dp)
            )
        }

        item(key = "settings_footer") {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 12.dp, bottom = 6.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(
                    text = "Mailx · Rust Core (Carbon Slate v3)",
                    style = MaterialTheme.typography.labelMedium,
                    color = scheme.onSurfaceVariant,
                    textAlign = TextAlign.Center
                )
                Text(
                    text = "${if (isWebSession) "Full Web Session" else "Access Key Lite"} · $baseUrl",
                    style = MaterialTheme.typography.bodySmall,
                    color = scheme.onSurfaceVariant,
                    textAlign = TextAlign.Center
                )
            }
        }
    }

    if (showDomainDialog) {
        MailxOptionPickerDialog(
            title = "Default Domain",
            subtitle = "Choose the default domain for newly created aliases.",
            options = defaultsState.availableDomains.map { it to "@$it" },
            selectedKey = defaultsState.defaultDomain,
            onSelect = { dom ->
                onUpdateDefaultDomain(dom)
                showDomainDialog = false
            },
            onDismiss = { showDomainDialog = false }
        )
    }

    if (showRecipientDialog) {
        if (defaultsState.availableRecipients.isNotEmpty()) {
            MailxOptionPickerDialog(
                title = "Default Recipient",
                subtitle = "Choose the verified destination address for newly created aliases.",
                options = defaultsState.availableRecipients.map { it to it },
                selectedKey = defaultsState.defaultRecipient,
                onSelect = { rec ->
                    onUpdateDefaultRecipient(rec)
                    showRecipientDialog = false
                },
                onDismiss = { showRecipientDialog = false }
            )
        } else {
            var customRec by remember { mutableStateOf(defaultsState.defaultRecipient) }
            MailxModernDialog(
                title = "Default Recipient",
                subtitle = "Enter the default forwarding destination address.",
                icon = MailxIcons.Inbox,
                confirmText = "Save",
                onConfirm = {
                    showRecipientDialog = false
                    if (customRec.isNotBlank()) onUpdateDefaultRecipient(customRec.trim())
                },
                onDismiss = { showRecipientDialog = false }
            ) {
                OutlinedTextField(
                    value = customRec,
                    onValueChange = { customRec = it },
                    label = { Text("Recipient Email Address") },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    colors = mailxTextFieldColors(),
                    modifier = Modifier.fillMaxWidth()
                )
            }
        }
    }

    if (showFormatDialog) {
        val formats = listOf("words", "random", "uuid")
        MailxOptionPickerDialog(
            title = "Default Alias Format",
            subtitle = "Select how random aliases are generated by default.",
            options = formats.map { it to formatAliasTypeLabel(it) },
            selectedKey = defaultsState.defaultFormat,
            onSelect = { fmt ->
                onUpdateDefaultFormat(fmt)
                showFormatDialog = false
            },
            onDismiss = { showFormatDialog = false }
        )
    }

    if (showFromNameDialog) {
        var nameInput by remember { mutableStateOf(defaultsState.defaultFromName) }
        MailxSheetScaffold(
            title = "Default Sender Name",
            subtitle = "Display name used when replying or sending via an alias (leave blank to use the alias address).",
            onDismiss = { showFromNameDialog = false }
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                OutlinedTextField(
                    value = nameInput,
                    onValueChange = { nameInput = it },
                    label = { Text("Sender Display Name") },
                    placeholder = { Text("e.g. Alex Privacy") },
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp),
                    colors = mailxTextFieldColors(),
                    modifier = Modifier.fillMaxWidth()
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    MailxTonalButton(
                        text = "Cancel",
                        onClick = { showFromNameDialog = false },
                        modifier = Modifier.weight(1f),
                        height = 48.dp
                    )
                    MailxPrimaryButton(
                        text = "Save Name",
                        onClick = {
                            showFromNameDialog = false
                            onUpdateDefaultFromName(nameInput.trim())
                        },
                        modifier = Modifier.weight(1f),
                        height = 48.dp
                    )
                }
            }
        }
    }

    if (showUnsubscribeDialog) {
        MailxOptionPickerDialog(
            title = "List-Unsubscribe Action",
            subtitle = "Choose how List-Unsubscribe headers are processed in forwarded emails.",
            options = MailxRuleCatalog.unsubscribeBehaviours,
            selectedKey = defaultsState.unsubscribeBehaviour,
            onSelect = { code ->
                onUpdateUnsubscribeBehaviour(code)
                showUnsubscribeDialog = false
            },
            onDismiss = { showUnsubscribeDialog = false }
        )
    }
}
