package net.mailx.android.ui.screens

import android.os.Build
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.ui.components.*
import net.mailx.android.ui.model.*
import net.mailx.android.ui.theme.LocalMailxDarkTheme
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.MailxAccentPalette
import net.mailx.android.ui.theme.MailxAliasNoteColor
import net.mailx.android.ui.theme.MailxAppIcon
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
    onUpdateAliasNoteColor: (MailxAliasNoteColor) -> Unit = {},
    onUpdateAppIcon: (MailxAppIcon) -> Unit = {},
    onReplaySplash: () -> Unit = {},
    onUpdateStartTab: (String) -> Unit = {},
    onToggleExpressiveMotion: (Boolean) -> Unit = {},
    onToggleReducedMotion: (Boolean) -> Unit = {},
    onSyncDefaults: () -> Unit,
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
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalMailxSemanticColors.current
    val isDarkTheme = LocalMailxDarkTheme.current
    var showDomainDialog by remember { mutableStateOf(false) }
    var showRecipientDialog by remember { mutableStateOf(false) }
    var showFormatDialog by remember { mutableStateOf(false) }
    var showFromNameDialog by remember { mutableStateOf(false) }
    var showUnsubscribeDialog by remember { mutableStateOf(false) }

    val darkModeLabel = when (themeState.darkModeMode) { 1 -> "Dark"; 0 -> "Light"; else -> "System" }
    val motionModeLabel = when { themeState.reducedMotionEnabled -> "Reduced"; themeState.expressiveMotionEnabled -> "Spring"; else -> "Standard" }
    val editOrLock = if (isWebSession) MailxIcons.Edit3 else MailxIcons.Lock
    val chevronOrLock = if (isWebSession) MailxIcons.ChevronRight else MailxIcons.Lock

    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 40.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item(key = "header_appearance") { MailxSectionHeader("Appearance & Display") }
        item(key = "group_appearance") {
            val colorModes = listOf(1 to "Dark", -1 to "System", 0 to "Light")
            val palettes = MailxAccentPalette.entries
            val appIcons = MailxAppIcon.entries
            val noteColors = MailxAliasNoteColor.entries
            val startTabs = listOf("overview" to "Overview", "aliases" to "Aliases")
            val currentAppIcon = themeState.appIcon
            val currentNoteColor = themeState.aliasNoteColor
            val currentNoteTint = if (isDarkTheme) currentNoteColor.dark else currentNoteColor.light
            MailxSettingsGroupCard {
                Column(Modifier.fillMaxWidth().padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Color Mode", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Text("$darkModeLabel · $motionModeLabel", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                    MailxSegmentedControl(colorModes.map { it.second }, colorModes.indexOfFirst { it.first == themeState.darkModeMode }.coerceAtLeast(0), { onUpdateDarkModeMode(colorModes[it].first) }, compact = true)
                }
                MailxGroupDivider(startIndent = false)
                Column(Modifier.fillMaxWidth().padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Accent Palette", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Text(if (themeState.dynamicColorEnabled && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) "Dynamic Override" else themeState.accentPalette.label, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                    MailxSegmentedControl(listOf("Monochrome", "Cobalt", "Copper"), palettes.indexOf(themeState.accentPalette).coerceAtLeast(0), {
                        if (themeState.dynamicColorEnabled) onToggleDynamicColor(false)
                        onUpdateAccentPalette(palettes[it])
                    }, compact = true)
                }
                MailxGroupDivider(startIndent = false)
                Column(Modifier.fillMaxWidth().padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text("App Icon", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                            Text(currentAppIcon.label, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                        }
                        Surface(
                            onClick = onReplaySplash,
                            shape = RoundedCornerShape(999.dp),
                            color = scheme.surfaceContainerHigh
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(4.dp)
                            ) {
                                Icon(MailxIcons.Play, "Preview splash animation", tint = scheme.primary, modifier = Modifier.size(13.dp))
                                Text("Preview", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                            }
                        }
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        appIcons.forEach { iconOption ->
                            val selected = iconOption == currentAppIcon
                            Column(
                                modifier = Modifier
                                    .weight(1f)
                                    .clip(RoundedCornerShape(14.dp))
                                    .clickable { onUpdateAppIcon(iconOption) }
                                    .padding(vertical = 4.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(5.dp)
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(52.dp)
                                        .clip(RoundedCornerShape(15.dp))
                                        .then(
                                            if (selected) {
                                                Modifier.border(2.25.dp, scheme.primary, RoundedCornerShape(15.dp))
                                            } else {
                                                Modifier.border(0.75.dp, scheme.outlineVariant, RoundedCornerShape(15.dp))
                                            }
                                        )
                                        .padding(3.dp),
                                    contentAlignment = Alignment.Center
                                ) {
                                    MailxBrandEmblem(size = 46.dp, appIcon = iconOption, useDarkTile = true)
                                    if (selected) {
                                        Box(
                                            modifier = Modifier
                                                .align(Alignment.BottomEnd)
                                                .size(16.dp)
                                                .clip(CircleShape)
                                                .background(scheme.primary),
                                            contentAlignment = Alignment.Center
                                        ) {
                                            Icon(MailxIcons.Check, iconOption.label, tint = scheme.onPrimary, modifier = Modifier.size(11.dp))
                                        }
                                    }
                                }
                                Text(
                                    text = iconOption.shortLabel,
                                    fontSize = 12.sp,
                                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                                    color = if (selected) scheme.onSurface else scheme.onSurfaceVariant,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    textAlign = TextAlign.Center
                                )
                            }
                        }
                    }
                }
                MailxGroupDivider(startIndent = false)
                Column(Modifier.fillMaxWidth().padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Alias Note Color", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Surface(shape = RoundedCornerShape(6.dp), color = currentNoteTint.copy(alpha = 0.16f)) {
                            Text(currentNoteColor.label, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = currentNoteTint, modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp))
                        }
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        noteColors.forEach { opt ->
                            val swatch = if (isDarkTheme) opt.dark else opt.light
                            val selected = opt == currentNoteColor
                            Box(
                                modifier = Modifier.size(48.dp).clip(CircleShape).clickable { onUpdateAliasNoteColor(opt) },
                                contentAlignment = Alignment.Center
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(30.dp)
                                        .clip(CircleShape)
                                        .background(swatch)
                                        .then(if (selected) Modifier.border(2.5.dp, scheme.onSurface, CircleShape) else Modifier.border(1.dp, scheme.outlineVariant, CircleShape)),
                                    contentAlignment = Alignment.Center
                                ) {
                                    if (selected) Icon(MailxIcons.Check, opt.label, tint = if (isDarkTheme) scheme.surface else scheme.onPrimary, modifier = Modifier.size(16.dp))
                                }
                            }
                        }
                    }
                }
                MailxGroupDivider(startIndent = false)
                Column(Modifier.fillMaxWidth().padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Start Screen", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Text(if (themeState.startTabKey == "aliases") "Aliases" else "Overview", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                    MailxSegmentedControl(startTabs.map { it.second }, startTabs.indexOfFirst { it.first == themeState.startTabKey }.coerceAtLeast(0), { onUpdateStartTab(startTabs[it].first) }, compact = true)
                }
                MailxGroupDivider(startIndent = false)
                MailxSectionRow("Pure Black Surface (AMOLED)", "True #000000 OLED background with matte carbon cards", MailxIcons.Contrast, showSwitch = true, switchChecked = themeState.amoledDarkEnabled, onSwitchChange = onToggleAmoledDark, grouped = true)
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                    MailxGroupDivider()
                    MailxSectionRow("Dynamic Wallpaper Accents", "Adapt primary accent to Android wallpaper while keeping Carbon Slate surfaces", MailxIcons.Palette, showSwitch = true, switchChecked = themeState.dynamicColorEnabled, onSwitchChange = onToggleDynamicColor, grouped = true)
                }
                MailxGroupDivider()
                MailxSectionRow("Expressive Spring Motion", "Optional spring physics across sheets and navigation", MailxIcons.Sparkles, showSwitch = true, enabled = !themeState.reducedMotionEnabled, switchChecked = themeState.expressiveMotionEnabled && !themeState.reducedMotionEnabled, onSwitchChange = onToggleExpressiveMotion, grouped = true)
                MailxGroupDivider()
                MailxSectionRow("Reduced Motion", "Disable non-essential animations and transitions", MailxIcons.MotionOff, showSwitch = true, switchChecked = themeState.reducedMotionEnabled, onSwitchChange = onToggleReducedMotion, grouped = true)
            }
        }

        item(key = "header_defaults") {
            MailxSectionHeader("Server Forwarding Defaults", actionText = if (isWebSession) "Sync" else null, onActionClick = if (isWebSession) onSyncDefaults else null, modifier = Modifier.padding(top = 4.dp))
        }
        item(key = "group_forwarding_defaults") {
            MailxSettingsGroupCard {
                if (!isWebSession) {
                    Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Box(Modifier.size(8.dp).clip(CircleShape).background(semantics.paused))
                        Text("Access Key Lite session: server-side defaults require an Email/Passkey web session.", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                    MailxGroupDivider(startIndent = false)
                }
                MailxSectionRow("Default Domain", "Primary domain used when creating new aliases", MailxIcons.Globe, iconTint = semantics.relay, trailingBadge = "@${defaultsState.defaultDomain}", endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showDomainDialog = true }) else null)
                MailxGroupDivider()
                MailxSectionRow("Default Recipient", defaultsState.defaultRecipient.ifBlank { "Select default forwarding recipient" }, MailxIcons.Inbox, iconTint = semantics.forwarded, endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showRecipientDialog = true }) else null)
                MailxGroupDivider()
                MailxSectionRow("Default Alias Format", formatAliasTypeLabel(defaultsState.defaultFormat), MailxIcons.AtSign, iconTint = scheme.secondary, trailingBadge = defaultsState.defaultFormat.uppercase(), endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showFormatDialog = true }) else null)
                MailxGroupDivider()
                MailxSectionRow("Default Sender Name", defaultsState.defaultFromName.ifBlank { "Uses the alias address when left blank" }, MailxIcons.User, iconTint = semantics.relay, endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showFromNameDialog = true }) else null)
                MailxGroupDivider()
                MailxSectionRow("Include Relay Banner Header", "Show 'Sent to <alias> from <sender>' header in forwarded emails", MailxIcons.Mail, iconTint = semantics.relay, showSwitch = true, enabled = isWebSession, switchChecked = !defaultsState.removeHeader, onSwitchChange = onUpdateIncludeMailxHeader, grouped = true)
                MailxGroupDivider()
                MailxSectionRow("Strip Spy Pixels & Trackers", "Automatically remove tracking pixels and spy links before forwarding", MailxIcons.ShieldCheck, iconTint = semantics.forwarded, showSwitch = true, enabled = isWebSession, switchChecked = defaultsState.blockTrackers, onSwitchChange = onUpdateBlockTrackers, grouped = true)
                MailxGroupDivider()
                MailxSectionRow("List-Unsubscribe Action", MailxRuleCatalog.unsubscribeLabel(defaultsState.unsubscribeBehaviour), MailxIcons.Ban, iconTint = semantics.paused, endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showUnsubscribeDialog = true }) else null)
            }
        }

        item(key = "header_diagnostics") { MailxSectionHeader("Diagnostics & Delivery Logs", modifier = Modifier.padding(top = 4.dp)) }
        item(key = "group_diagnostics") {
            MailxSettingsGroupCard {
                MailxSectionRow("Diagnostic Issue Logging", if (isWebSession) "Record delivery errors, bounces, and rule blocks" else "Requires Email or Passkey web session", MailxIcons.Bug, iconTint = semantics.paused, showSwitch = true, enabled = isWebSession, switchChecked = defaultsState.logIssues, onSwitchChange = onUpdateLogIssues, grouped = true)
                MailxGroupDivider()
                MailxSectionRow("Inspect Delivery & Bounce Logs", if (isWebSession) "View MTA delivery logs, raw bounce files & server health" else "Requires Email or Passkey web session", MailxIcons.Notes, iconTint = semantics.relay, endIcon = chevronOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) onOpenDiagnosticsSheet else null)
            }
        }

        item(key = "header_manage_data") { MailxSectionHeader("Account, Security & Backup", modifier = Modifier.padding(top = 4.dp)) }
        item(key = "group_account_security") {
            MailxSettingsGroupCard {
                MailxSectionRow("Account, 2FA, Passkeys & CSV", if (isWebSession) "Manage TOTP, passkeys, API access keys, and CSV import/export" else "Requires Email or Passkey web session", MailxIcons.UserCog, iconTint = scheme.secondary, endIcon = chevronOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) onOpenAccountSheet else null)
                MailxGroupDivider()
                MailxSectionRow("App Lock", "Require biometrics or device screen lock when reopening Mailx", MailxIcons.Lock, showSwitch = true, switchChecked = biometricEnabled, onSwitchChange = onToggleBiometric, grouped = true)
                MailxGroupDivider()
                MailxSectionRow("Alias System Search & Shortcuts", "Optional: exposes alias addresses to device search and launcher", MailxIcons.Search, showSwitch = true, switchChecked = aliasSearchEnabled, onSwitchChange = onToggleAliasSearch, grouped = true)
                MailxGroupDivider()
                MailxSectionRow("Encrypted Settings Backup", "Export or restore a password-protected local backup", MailxIcons.ShieldCheck, endIcon = MailxIcons.ChevronRight, grouped = true, onClick = onOpenBackupDialog)
                MailxGroupDivider()
                MailxSectionRow("Service Announcements", "Instance updates and operational notices", MailxIcons.Megaphone, iconTint = semantics.relay, endIcon = MailxIcons.ChevronRight, grouped = true, onClick = onOpenAnnouncementsSheet)
            }
        }

        item(key = "section_reset_logout") {
            MailxSectionRow("Sign Out & Clear Cache", "Wipe encrypted credentials and local cache from this device", MailxIcons.LogOut, accentColor = scheme.error, onClick = onRequestLogout, modifier = Modifier.padding(top = 2.dp))
        }
        item(key = "settings_footer") {
            Column(Modifier.fillMaxWidth().padding(top = 12.dp, bottom = 6.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text("Mailx · Rust Core (Carbon Slate v3)", style = MaterialTheme.typography.labelMedium, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center)
                Text("${if (isWebSession) "Full Web Session" else "Access Key Lite"} · $baseUrl", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center)
            }
        }
    }

    if (showDomainDialog) {
        MailxOptionPickerDialog("Default Domain", "Choose the default domain for newly created aliases.", defaultsState.availableDomains.map { it to "@$it" }, defaultsState.defaultDomain, { onUpdateDefaultDomain(it); showDomainDialog = false }, { showDomainDialog = false })
    }
    if (showRecipientDialog) {
        if (defaultsState.availableRecipients.isNotEmpty()) {
            MailxOptionPickerDialog("Default Recipient", "Choose the verified destination address for newly created aliases.", defaultsState.availableRecipients.map { it to it }, defaultsState.defaultRecipient, { onUpdateDefaultRecipient(it); showRecipientDialog = false }, { showRecipientDialog = false })
        } else {
            var customRec by remember { mutableStateOf(defaultsState.defaultRecipient) }
            MailxModernDialog("Default Recipient", "Enter the default forwarding destination address.", MailxIcons.Inbox, confirmText = "Save", onConfirm = { showRecipientDialog = false; if (customRec.isNotBlank()) onUpdateDefaultRecipient(customRec.trim()) }, onDismiss = { showRecipientDialog = false }) {
                MailxInputField(customRec, { customRec = it }, label = "Recipient Email Address")
            }
        }
    }
    if (showFormatDialog) {
        MailxOptionPickerDialog("Default Alias Format", "Select how random aliases are generated by default.", listOf("words", "random", "uuid").map { it to formatAliasTypeLabel(it) }, defaultsState.defaultFormat, { onUpdateDefaultFormat(it); showFormatDialog = false }, { showFormatDialog = false })
    }
    if (showFromNameDialog) {
        var nameInput by remember { mutableStateOf(defaultsState.defaultFromName) }
        MailxSheetScaffold("Default Sender Name", "Display name used when replying or sending via an alias (leave blank to use the alias address).", onDismiss = { showFromNameDialog = false }) {
            Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                MailxInputField(nameInput, { nameInput = it }, label = "Sender Display Name", placeholder = "e.g. Alex Privacy")
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    MailxTonalButton("Cancel", { showFromNameDialog = false }, Modifier.weight(1f), height = 48.dp)
                    MailxPrimaryButton("Save Name", { showFromNameDialog = false; onUpdateDefaultFromName(nameInput.trim()) }, Modifier.weight(1f), height = 48.dp)
                }
            }
        }
    }
    if (showUnsubscribeDialog) {
        MailxOptionPickerDialog("List-Unsubscribe Action", "Choose how List-Unsubscribe headers are processed in forwarded emails.", MailxRuleCatalog.unsubscribeBehaviours, defaultsState.unsubscribeBehaviour, { onUpdateUnsubscribeBehaviour(it); showUnsubscribeDialog = false }, { showUnsubscribeDialog = false })
    }
}
