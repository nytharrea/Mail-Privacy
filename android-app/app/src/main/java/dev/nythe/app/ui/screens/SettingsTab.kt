package dev.nythe.app.ui.screens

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
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.*
import dev.nythe.app.ui.theme.LocalNytheDarkTheme
import dev.nythe.app.ui.theme.LocalNytheSemanticColors
import dev.nythe.app.ui.theme.NytheAccentPalette
import dev.nythe.app.ui.theme.NytheAliasNoteColor
import dev.nythe.app.ui.theme.NytheAppIcon
import dev.nythe.app.ui.theme.NytheIcons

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
    onUpdateIncludeRelayHeader: (Boolean) -> Unit = {},
    onUpdateBlockTrackers: (Boolean) -> Unit = {},
    onUpdateUnsubscribeBehaviour: (Int) -> Unit = {},
    onUpdateLogIssues: (Boolean) -> Unit = {},
    onUpdateDarkModeMode: (Int) -> Unit = {},
    onToggleDynamicColor: (Boolean) -> Unit,
    onToggleAmoledDark: (Boolean) -> Unit,
    onUpdateAccentPalette: (NytheAccentPalette) -> Unit = {},
    onUpdateAliasNoteColor: (NytheAliasNoteColor) -> Unit = {},
    onUpdateAppIcon: (NytheAppIcon) -> Unit = {},
    onReplaySplash: () -> Unit = {},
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
    val semantics = LocalNytheSemanticColors.current
    val isDarkTheme = LocalNytheDarkTheme.current
    var showDomainDialog by remember { mutableStateOf(false) }
    var showRecipientDialog by remember { mutableStateOf(false) }
    var showFormatDialog by remember { mutableStateOf(false) }
    var showFromNameDialog by remember { mutableStateOf(false) }
    var showUnsubscribeDialog by remember { mutableStateOf(false) }

    val darkModeLabel = when (themeState.darkModeMode) { 1 -> "Dark"; 0 -> "Light"; else -> "System" }
    val motionModeLabel = when { themeState.reducedMotionEnabled -> "Reduced"; themeState.expressiveMotionEnabled -> "Spring"; else -> "Standard" }
    val editOrLock = if (isWebSession) NytheIcons.Edit3 else NytheIcons.Lock
    val chevronOrLock = if (isWebSession) NytheIcons.ChevronRight else NytheIcons.Lock

    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 40.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item(key = "header_appearance") { NytheSectionHeader("Appearance & Display") }
        item(key = "group_appearance") {
            val colorModes = listOf(1 to "Dark", -1 to "System", 0 to "Light")
            val palettes = NytheAccentPalette.entries
            val appIcons = NytheAppIcon.entries
            val noteColors = NytheAliasNoteColor.entries
            val currentAppIcon = themeState.appIcon
            val currentNoteColor = themeState.aliasNoteColor
            val currentNoteTint = if (isDarkTheme) currentNoteColor.dark else currentNoteColor.light
            NytheSettingsGroupCard {
                Column(Modifier.fillMaxWidth().padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Color Mode", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Text("$darkModeLabel · $motionModeLabel", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                    NytheSegmentedControl(colorModes.map { it.second }, colorModes.indexOfFirst { it.first == themeState.darkModeMode }.coerceAtLeast(0), { onUpdateDarkModeMode(colorModes[it].first) }, compact = true)
                }
                NytheGroupDivider(startIndent = false)
                Column(Modifier.fillMaxWidth().padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Accent Palette", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Text(if (themeState.dynamicColorEnabled && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) "Dynamic Override" else themeState.accentPalette.label, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                    NytheSegmentedControl(listOf("Monochrome", "Cobalt", "Copper"), palettes.indexOf(themeState.accentPalette).coerceAtLeast(0), {
                        if (themeState.dynamicColorEnabled) onToggleDynamicColor(false)
                        onUpdateAccentPalette(palettes[it])
                    }, compact = true)
                }
                NytheGroupDivider(startIndent = false)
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
                                Icon(NytheIcons.Play, "Preview splash animation", tint = scheme.primary, modifier = Modifier.size(13.dp))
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
                                    NytheBrandEmblem(size = 46.dp, appIcon = iconOption, useDarkTile = true)
                                    if (selected) {
                                        Box(
                                            modifier = Modifier
                                                .align(Alignment.BottomEnd)
                                                .size(16.dp)
                                                .clip(CircleShape)
                                                .background(scheme.primary),
                                            contentAlignment = Alignment.Center
                                        ) {
                                            Icon(NytheIcons.Check, iconOption.label, tint = scheme.onPrimary, modifier = Modifier.size(11.dp))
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
                NytheGroupDivider(startIndent = false)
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
                                    if (selected) Icon(NytheIcons.Check, opt.label, tint = if (isDarkTheme) scheme.surface else scheme.onPrimary, modifier = Modifier.size(16.dp))
                                }
                            }
                        }
                    }
                }
                NytheGroupDivider(startIndent = false)
                NytheSectionRow("Pure Black Surface (AMOLED)", "True #000000 OLED background with matte carbon cards", NytheIcons.Contrast, showSwitch = true, switchChecked = themeState.amoledDarkEnabled, onSwitchChange = onToggleAmoledDark, grouped = true)
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                    NytheGroupDivider()
                    NytheSectionRow("Dynamic Wallpaper Accents", "Adapt primary accent to Android wallpaper while keeping Carbon Slate surfaces", NytheIcons.Palette, showSwitch = true, switchChecked = themeState.dynamicColorEnabled, onSwitchChange = onToggleDynamicColor, grouped = true)
                }
                NytheGroupDivider()
                NytheSectionRow("Expressive Spring Motion", "Optional spring physics across sheets and navigation", NytheIcons.Sparkles, showSwitch = true, enabled = !themeState.reducedMotionEnabled, switchChecked = themeState.expressiveMotionEnabled && !themeState.reducedMotionEnabled, onSwitchChange = onToggleExpressiveMotion, grouped = true)
                NytheGroupDivider()
                NytheSectionRow("Reduced Motion", "Disable non-essential animations and transitions", NytheIcons.MotionOff, showSwitch = true, switchChecked = themeState.reducedMotionEnabled, onSwitchChange = onToggleReducedMotion, grouped = true)
            }
        }

        item(key = "header_defaults") {
            NytheSectionHeader("Server Forwarding Defaults", actionText = if (isWebSession) "Sync" else null, onActionClick = if (isWebSession) onSyncDefaults else null, modifier = Modifier.padding(top = 4.dp))
        }
        item(key = "group_forwarding_defaults") {
            NytheSettingsGroupCard {
                if (!isWebSession) {
                    Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Box(Modifier.size(8.dp).clip(CircleShape).background(semantics.paused))
                        Text("Access Key Lite session: server-side defaults require an Email/Passkey web session.", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                    NytheGroupDivider(startIndent = false)
                }
                NytheSectionRow("Default Domain", "Primary domain used when creating new aliases", NytheIcons.Globe, iconTint = semantics.relay, trailingBadge = "@${defaultsState.defaultDomain}", endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showDomainDialog = true }) else null)
                NytheGroupDivider()
                NytheSectionRow("Default Recipient", defaultsState.defaultRecipient.ifBlank { "Select default forwarding recipient" }, NytheIcons.Inbox, iconTint = semantics.forwarded, endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showRecipientDialog = true }) else null)
                NytheGroupDivider()
                NytheSectionRow("Default Alias Format", formatAliasTypeLabel(defaultsState.defaultFormat), NytheIcons.AtSign, iconTint = scheme.secondary, trailingBadge = defaultsState.defaultFormat.uppercase(), endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showFormatDialog = true }) else null)
                NytheGroupDivider()
                NytheSectionRow("Default Sender Name", defaultsState.defaultFromName.ifBlank { "Uses the alias address when left blank" }, NytheIcons.User, iconTint = semantics.relay, endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showFromNameDialog = true }) else null)
                NytheGroupDivider()
                NytheSectionRow("Include Relay Banner Header", "Show 'Sent to <alias> from <sender>' header in forwarded emails", NytheIcons.Mail, iconTint = semantics.relay, showSwitch = true, enabled = isWebSession, switchChecked = !defaultsState.removeHeader, onSwitchChange = onUpdateIncludeRelayHeader, grouped = true)
                NytheGroupDivider()
                NytheSectionRow("Strip Spy Pixels & Trackers", "Automatically remove tracking pixels and spy links before forwarding", NytheIcons.ShieldCheck, iconTint = semantics.forwarded, showSwitch = true, enabled = isWebSession, switchChecked = defaultsState.blockTrackers, onSwitchChange = onUpdateBlockTrackers, grouped = true)
                NytheGroupDivider()
                NytheSectionRow("List-Unsubscribe Action", NytheRuleCatalog.unsubscribeLabel(defaultsState.unsubscribeBehaviour), NytheIcons.Ban, iconTint = semantics.paused, endIcon = editOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) ({ showUnsubscribeDialog = true }) else null)
            }
        }

        item(key = "header_diagnostics") { NytheSectionHeader("Diagnostics & Delivery Logs", modifier = Modifier.padding(top = 4.dp)) }
        item(key = "group_diagnostics") {
            NytheSettingsGroupCard {
                NytheSectionRow("Diagnostic Issue Logging", if (isWebSession) "Record delivery errors, bounces, and rule blocks" else "Requires Email or Passkey web session", NytheIcons.Bug, iconTint = semantics.paused, showSwitch = true, enabled = isWebSession, switchChecked = defaultsState.logIssues, onSwitchChange = onUpdateLogIssues, grouped = true)
                NytheGroupDivider()
                NytheSectionRow("Inspect Delivery & Bounce Logs", if (isWebSession) "View MTA delivery logs, raw bounce files & server health" else "Requires Email or Passkey web session", NytheIcons.Notes, iconTint = semantics.relay, endIcon = chevronOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) onOpenDiagnosticsSheet else null)
            }
        }

        item(key = "header_manage_data") { NytheSectionHeader("Account, Security & Backup", modifier = Modifier.padding(top = 4.dp)) }
        item(key = "group_account_security") {
            NytheSettingsGroupCard {
                NytheSectionRow("Account, 2FA, Passkeys & CSV", if (isWebSession) "Manage TOTP, passkeys, API access keys, and CSV import/export" else "Requires Email or Passkey web session", NytheIcons.UserCog, iconTint = scheme.secondary, endIcon = chevronOrLock, enabled = isWebSession, grouped = true, onClick = if (isWebSession) onOpenAccountSheet else null)
                NytheGroupDivider()
                NytheSectionRow("App Lock", "Require biometrics or device screen lock when reopening Nythe", NytheIcons.Lock, showSwitch = true, switchChecked = biometricEnabled, onSwitchChange = onToggleBiometric, grouped = true)
                NytheGroupDivider()
                NytheSectionRow("Alias System Search & Shortcuts", "Optional: exposes alias addresses to device search and launcher", NytheIcons.Search, showSwitch = true, switchChecked = aliasSearchEnabled, onSwitchChange = onToggleAliasSearch, grouped = true)
                NytheGroupDivider()
                NytheSectionRow("Encrypted Settings Backup", "Export or restore a password-protected local backup", NytheIcons.ShieldCheck, endIcon = NytheIcons.ChevronRight, grouped = true, onClick = onOpenBackupDialog)
                NytheGroupDivider()
                NytheSectionRow("Service Announcements", "Instance updates and operational notices", NytheIcons.Megaphone, iconTint = semantics.relay, endIcon = NytheIcons.ChevronRight, grouped = true, onClick = onOpenAnnouncementsSheet)
            }
        }

        item(key = "section_reset_logout") {
            NytheSectionRow("Sign Out & Clear Cache", "Wipe encrypted credentials and local cache from this device", NytheIcons.LogOut, accentColor = scheme.error, onClick = onRequestLogout, modifier = Modifier.padding(top = 2.dp))
        }
        item(key = "settings_footer") {
            Column(Modifier.fillMaxWidth().padding(top = 12.dp, bottom = 6.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text("Nythe · Independent open-source email alias client", style = MaterialTheme.typography.labelMedium, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center)
                Text("${if (isWebSession) "Full Web Session" else "Access Key Lite"} · $baseUrl", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center)
            }
        }
    }

    if (showDomainDialog) {
        NytheOptionPickerDialog("Default Domain", "Choose the default domain for newly created aliases.", defaultsState.availableDomains.map { it to "@$it" }, defaultsState.defaultDomain, { onUpdateDefaultDomain(it); showDomainDialog = false }, { showDomainDialog = false })
    }
    if (showRecipientDialog) {
        if (defaultsState.availableRecipients.isNotEmpty()) {
            NytheOptionPickerDialog("Default Recipient", "Choose the verified destination address for newly created aliases.", defaultsState.availableRecipients.map { it to it }, defaultsState.defaultRecipient, { onUpdateDefaultRecipient(it); showRecipientDialog = false }, { showRecipientDialog = false })
        } else {
            var customRec by remember { mutableStateOf(defaultsState.defaultRecipient) }
            NytheModernDialog("Default Recipient", "Enter the default forwarding destination address.", NytheIcons.Inbox, confirmText = "Save", onConfirm = { showRecipientDialog = false; if (customRec.isNotBlank()) onUpdateDefaultRecipient(customRec.trim()) }, onDismiss = { showRecipientDialog = false }) {
                NytheInputField(customRec, { customRec = it }, label = "Recipient Email Address")
            }
        }
    }
    if (showFormatDialog) {
        NytheOptionPickerDialog("Default Alias Format", "Select how random aliases are generated by default.", listOf("words", "random", "uuid").map { it to formatAliasTypeLabel(it) }, defaultsState.defaultFormat, { onUpdateDefaultFormat(it); showFormatDialog = false }, { showFormatDialog = false })
    }
    if (showFromNameDialog) {
        var nameInput by remember { mutableStateOf(defaultsState.defaultFromName) }
        NytheSheetScaffold("Default Sender Name", "Display name used when replying or sending via an alias (leave blank to use the alias address).", onDismiss = { showFromNameDialog = false }) {
            Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                NytheInputField(nameInput, { nameInput = it }, label = "Sender Display Name", placeholder = "e.g. Alex Privacy")
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    NytheTonalButton("Cancel", { showFromNameDialog = false }, Modifier.weight(1f), height = 48.dp)
                    NythePrimaryButton("Save Name", { showFromNameDialog = false; onUpdateDefaultFromName(nameInput.trim()) }, Modifier.weight(1f), height = 48.dp)
                }
            }
        }
    }
    if (showUnsubscribeDialog) {
        NytheOptionPickerDialog("List-Unsubscribe Action", "Choose how List-Unsubscribe headers are processed in forwarded emails.", NytheRuleCatalog.unsubscribeBehaviours, defaultsState.unsubscribeBehaviour, { onUpdateUnsubscribeBehaviour(it); showUnsubscribeDialog = false }, { showUnsubscribeDialog = false })
    }
}
