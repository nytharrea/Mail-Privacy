package dev.nythe.app.ui.screens

import android.os.Build
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.uniffi.*
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.*
import dev.nythe.app.ui.theme.*

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SettingsTab(
    baseUrl: String,
    isWebSession: Boolean = true,
    defaultsState: DefaultsUiState,
    recipients: List<UiRecipient> = emptyList(),
    themeState: ThemeUiState,
    onUpdateDefaultDomain: (String) -> Unit,
    onUpdateDefaultRecipient: (String) -> Unit = {},
    onRefreshRecipients: () -> Unit = {},
    onAddRecipient: (email: String, onDone: (Boolean) -> Unit) -> Unit = { _, cb -> cb(false) },
    onSendRecipientOtp: (recipientId: String) -> Unit = {},
    onVerifyRecipientOtp: (recipientId: String, otp: String, onDone: (Boolean) -> Unit) -> Unit = { _, _, cb -> cb(false) },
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
    blockScreenshotsEnabled: Boolean = true,
    onToggleBlockScreenshots: (Boolean) -> Unit = {},
    aliasSearchEnabled: Boolean = false,
    onToggleAliasSearch: (Boolean) -> Unit = {},
    onOpenBackupDialog: () -> Unit = {},
    onRequestLogout: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalNytheSemanticColors.current
    val isDarkTheme = LocalNytheDarkTheme.current
    var activeDialog by remember { mutableStateOf<String?>(null) }

    val supportsDynamic = Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
    val colorModes = remember { uniffiDarkModeOptions().map { it.code to it.label } }
    val labels = remember(themeState.darkModeMode, themeState.expressiveMotionEnabled, themeState.reducedMotionEnabled, isWebSession, baseUrl) {
        uniffiPresentSettingsLabels(themeState.darkModeMode, themeState.expressiveMotionEnabled, themeState.reducedMotionEnabled, isWebSession, baseUrl)
    }
    val schema = remember(defaultsState, themeState, isWebSession, supportsDynamic, biometricEnabled, blockScreenshotsEnabled, aliasSearchEnabled, baseUrl) {
        uniffiPresentSettingsSchema(defaultsState, themeState, isWebSession, supportsDynamic, biometricEnabled, blockScreenshotsEnabled, aliasSearchEnabled, baseUrl)
    }

    fun handleSwitch(key: String, checked: Boolean) = when (key) {
        "amoled_dark" -> onToggleAmoledDark(checked)
        "dynamic_color" -> onToggleDynamicColor(checked)
        "expressive_motion" -> onToggleExpressiveMotion(checked)
        "reduced_motion" -> onToggleReducedMotion(checked)
        "include_relay_header" -> onUpdateIncludeRelayHeader(checked)
        "block_trackers" -> onUpdateBlockTrackers(checked)
        "log_issues" -> onUpdateLogIssues(checked)
        "biometric_lock" -> onToggleBiometric(checked)
        "block_screenshots" -> onToggleBlockScreenshots(checked)
        "alias_search" -> onToggleAliasSearch(checked)
        else -> Unit
    }

    fun handleClick(key: String) = when (key) {
        "default_domain", "default_recipient", "default_format", "default_from_name", "unsubscribe_behaviour" -> activeDialog = key
        "open_diagnostics" -> onOpenDiagnosticsSheet()
        "open_account" -> onOpenAccountSheet()
        "open_backup" -> onOpenBackupDialog()
        "open_announcements" -> onOpenAnnouncementsSheet()
        "logout" -> onRequestLogout()
        else -> Unit
    }

    var showAppearanceStudio by remember { mutableStateOf(false) }

    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 40.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item(key = "header_appearance") { NytheSectionHeader("Appearance & Theme") }
        item(key = "group_appearance_entry") {
            val currentIcon = themeState.appIcon
            val currentNote = themeState.aliasNoteColor
            val surfaceLabel = if (isDarkTheme && themeState.amoledDarkEnabled) "AMOLED" else labels.modeSummary
            val accentLabel = if (themeState.dynamicColorEnabled && supportsDynamic) "Dynamic" else themeState.accentPalette.label
            NytheCard(
                radius = 18.dp,
                containerColor = scheme.surfaceContainerLow,
                borderColor = scheme.primary.copy(alpha = 0.38f),
                onClick = { showAppearanceStudio = true },
                contentPadding = PaddingValues(14.dp),
                spacing = 0.dp
            ) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    NytheBrandEmblem(size = 44.dp, appIcon = currentIcon, useDarkTile = true)
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                        Text("Theme Studio & App Icon", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Text(
                            "$accentLabel · $surfaceLabel · ${currentNote.label} notes",
                            style = MaterialTheme.typography.bodySmall,
                            color = scheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                    Icon(NytheIcons.ChevronRight, "Open Theme Studio", tint = scheme.primary, modifier = Modifier.size(18.dp))
                }
            }
        }

        schema.sections.forEach { sec ->
            item(key = "hdr_${sec.key}") {
                NytheSectionHeader(sec.title, actionText = sec.actionText, onActionClick = if (sec.actionText != null) onSyncDefaults else null, modifier = Modifier.padding(top = 4.dp))
            }
            item(key = "grp_${sec.key}") {
                NytheSettingsGroupCard {
                    sec.liteBanner?.let { banner ->
                        Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            Box(Modifier.size(8.dp).clip(CircleShape).background(semantics.paused))
                            Text(banner, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                        }
                        NytheGroupDivider(false)
                    }
                    sec.rows.forEachIndexed { idx, row ->
                        if (idx > 0) NytheGroupDivider()
                        NytheSchemaRow(row, onSwitchChange = { handleSwitch(row.actionKey, it) }, onClick = { handleClick(row.actionKey) })
                    }
                }
            }
        }

        item(key = "section_reset_logout") { NytheSchemaRow(schema.signOutRow, grouped = false, modifier = Modifier.padding(top = 2.dp), onClick = onRequestLogout) }
        item(key = "settings_footer") {
            Column(Modifier.fillMaxWidth().padding(top = 12.dp, bottom = 6.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text("Nythe · Independent open-source email alias client", style = MaterialTheme.typography.labelMedium, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center)
                val cleanFooter = remember(schema.footerLine) {
                    val trimmed = schema.footerLine.trim().trimEnd('·').trim()
                    if (trimmed.contains("v${dev.nythe.app.BuildConfig.VERSION_NAME}")) trimmed else "$trimmed · v${dev.nythe.app.BuildConfig.VERSION_NAME}"
                }
                Text(cleanFooter, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center)
            }
        }
    }

    when (activeDialog) {
        "default_domain" -> NytheOptionPickerDialog("Default Domain", "Choose the default domain for newly created aliases.", defaultsState.availableDomains.map { it to "@$it" }, defaultsState.defaultDomain, { onUpdateDefaultDomain(it); activeDialog = null }, { activeDialog = null })
        "default_recipient" -> DefaultRecipientPickerSheet(
            isWebSession = isWebSession,
            defaultRecipient = defaultsState.defaultRecipient,
            availableRecipients = defaultsState.availableRecipients,
            recipients = recipients,
            onRefreshRecipients = onRefreshRecipients,
            onSelectRecipient = { email ->
                onUpdateDefaultRecipient(email)
                activeDialog = null
            },
            onAddRecipient = onAddRecipient,
            onSendRecipientOtp = onSendRecipientOtp,
            onVerifyRecipientOtp = onVerifyRecipientOtp,
            onDismiss = { activeDialog = null }
        )
        "default_format" -> {
            val opts = remember { uniffiDefaultAliasFormatOptions().map { it.key to it.label } }
            NytheOptionPickerDialog("Default Alias Format", "Select how random aliases are generated by default.", opts, defaultsState.defaultFormat, { onUpdateDefaultFormat(it); activeDialog = null }, { activeDialog = null })
        }
        "default_from_name" -> {
            var nameInput by remember { mutableStateOf(defaultsState.defaultFromName) }
            NytheSheetScaffold("Default Sender Name", "Display name used when replying or sending via an alias (leave blank to use the alias address).", onDismiss = { activeDialog = null }) {
                Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                    NytheInputField(nameInput, { nameInput = it }, label = "Sender Display Name", placeholder = "e.g. Alex Privacy")
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        NytheTonalButton("Cancel", { activeDialog = null }, Modifier.weight(1f))
                        NythePrimaryButton("Save Name", { activeDialog = null; onUpdateDefaultFromName(nameInput.trim()) }, Modifier.weight(1f))
                    }
                }
            }
        }
        "unsubscribe_behaviour" -> NytheOptionPickerDialog("List-Unsubscribe Action", "Choose how List-Unsubscribe headers are processed in forwarded emails.", NytheRuleCatalog.unsubscribeBehaviours, defaultsState.unsubscribeBehaviour, { onUpdateUnsubscribeBehaviour(it); activeDialog = null }, { activeDialog = null })
    }

    if (showAppearanceStudio) {
        AppearanceStudioBottomSheet(
            themeState = themeState,
            isDarkTheme = isDarkTheme,
            supportsDynamic = supportsDynamic,
            modeSummary = labels.modeSummary,
            colorModes = colorModes,
            appearanceSwitches = schema.appearanceSwitches,
            onUpdateDarkModeMode = onUpdateDarkModeMode,
            onUpdateAppIcon = onUpdateAppIcon,
            onUpdateAccentPalette = onUpdateAccentPalette,
            onUpdateAliasNoteColor = onUpdateAliasNoteColor,
            onSwitchChange = ::handleSwitch,
            onReplaySplash = {
                showAppearanceStudio = false
                onReplaySplash()
            },
            onDismiss = { showAppearanceStudio = false }
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun AppearanceStudioBottomSheet(
    themeState: ThemeUiState,
    isDarkTheme: Boolean,
    supportsDynamic: Boolean,
    modeSummary: String,
    colorModes: List<Pair<Int, String>>,
    appearanceSwitches: List<ActionRowSchemaRecord>,
    onUpdateDarkModeMode: (Int) -> Unit,
    onUpdateAppIcon: (NytheAppIcon) -> Unit,
    onUpdateAccentPalette: (NytheAccentPalette) -> Unit,
    onUpdateAliasNoteColor: (NytheAliasNoteColor) -> Unit,
    onSwitchChange: (String, Boolean) -> Unit,
    onReplaySplash: () -> Unit,
    onDismiss: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalNytheSemanticColors.current
    val currentIcon = themeState.appIcon
    val currentNote = themeState.aliasNoteColor
    val noteTint = if (isDarkTheme) currentNote.dark else currentNote.light
    val surfaceLabel = if (isDarkTheme && themeState.amoledDarkEnabled) "AMOLED" else modeSummary
    val activeAccentLabel = if (themeState.dynamicColorEnabled && supportsDynamic) "Dynamic" else themeState.accentPalette.label
    val paletteSwatches = remember(isDarkTheme) {
        NytheAccentPalette.entries.associateWith { opt ->
            argbColor(uniffiResolveThemeTokens(isDarkTheme, false, opt.key).colors.primary)
        }
    }

    NytheSheetScaffold(
        title = "Theme Studio",
        subtitle = "Live preview across AMOLED, icons & notes",
        onDismiss = onDismiss,
        trailingHeaderContent = {
            Surface(
                onClick = onReplaySplash,
                shape = RoundedCornerShape(999.dp),
                color = scheme.surfaceContainerHigh,
                border = androidx.compose.foundation.BorderStroke(0.75.dp, scheme.outlineVariant)
            ) {
                Row(
                    Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp)
                ) {
                    Icon(NytheIcons.Play, null, tint = scheme.primary, modifier = Modifier.size(13.dp))
                    Text("Splash", style = MaterialTheme.typography.labelSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                }
            }
        }
    ) {
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
            NytheCard(
                radius = 18.dp,
                containerColor = scheme.surface,
                borderColor = scheme.primary.copy(alpha = 0.45f),
                contentPadding = PaddingValues(13.dp),
                spacing = 10.dp
            ) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    NytheBrandEmblem(size = 34.dp, appIcon = currentIcon, useDarkTile = isDarkTheme)
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        Text("Nythe Live Preview", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Text("$activeAccentLabel · $surfaceLabel", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                    NythePillBadge("Active", scheme.primaryContainer, scheme.onPrimaryContainer)
                }
                Surface(
                    shape = RoundedCornerShape(16.dp),
                    color = scheme.surfaceContainerLow,
                    border = androidx.compose.foundation.BorderStroke(1.dp, scheme.outlineVariant.copy(alpha = 0.5f)),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Row(
                        Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Box(Modifier.width(3.5.dp).height(32.dp).clip(RoundedCornerShape(2.dp)).background(semantics.statusActive))
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(
                                buildAnnotatedString {
                                    withStyle(SpanStyle(scheme.onSurface, 13.5.sp, FontWeight.SemiBold, fontFamily = FontFamily.Monospace)) { append("flight.booking") }
                                    withStyle(SpanStyle(scheme.primary.copy(alpha = 0.72f), 12.5.sp, FontWeight.Normal, fontFamily = FontFamily.Monospace)) { append("@nythe.net") }
                                },
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                Box(Modifier.size(6.dp).clip(CircleShape).background(noteTint))
                                Text("Travel · ${currentNote.label} note · 14 fwd", fontSize = 11.5.sp, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                        }
                        Box(
                            Modifier.size(36.dp).clip(RoundedCornerShape(11.dp)).background(scheme.surfaceContainerHigh),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(NytheIcons.Copy, null, tint = scheme.primary, modifier = Modifier.size(16.dp))
                        }
                    }
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Color Mode", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                val selectedIdx = colorModes.indexOfFirst { it.first == themeState.darkModeMode }.coerceAtLeast(0)
                NytheSegmentedControl(
                    options = colorModes.map { it.second },
                    selectedIndex = selectedIdx,
                    onSelect = { idx -> onUpdateDarkModeMode(colorModes[idx].first) },
                    compact = true
                )
            }

            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("App Icon", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                    Text("Syncs signature palette", style = MaterialTheme.typography.labelSmall, color = scheme.onSurfaceVariant)
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    NytheAppIcon.entries.forEach { opt ->
                        val sel = opt == currentIcon
                        Column(
                            Modifier
                                .weight(1f)
                                .clip(RoundedCornerShape(14.dp))
                                .clickable { onUpdateAppIcon(opt) }
                                .padding(vertical = 4.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(5.dp)
                        ) {
                            Box(
                                Modifier
                                    .size(50.dp)
                                    .clip(RoundedCornerShape(14.dp))
                                    .border(if (sel) 2.25.dp else 0.75.dp, if (sel) scheme.primary else scheme.outlineVariant, RoundedCornerShape(14.dp))
                                    .padding(3.dp),
                                contentAlignment = Alignment.Center
                            ) {
                                NytheBrandEmblem(size = 44.dp, appIcon = opt, useDarkTile = true)
                                if (sel) {
                                    Box(
                                        Modifier.align(Alignment.BottomEnd).size(16.dp).clip(CircleShape).background(scheme.primary),
                                        contentAlignment = Alignment.Center
                                    ) {
                                        Icon(NytheIcons.Check, opt.label, tint = scheme.onPrimary, modifier = Modifier.size(11.dp))
                                    }
                                }
                            }
                            Text(
                                opt.shortLabel,
                                fontSize = 11.5.sp,
                                fontWeight = if (sel) FontWeight.SemiBold else FontWeight.Normal,
                                color = if (sel) scheme.onSurface else scheme.onSurfaceVariant,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                textAlign = TextAlign.Center
                            )
                        }
                    }
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("Signature Palette", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                    NythePillBadge(activeAccentLabel, scheme.primaryContainer, scheme.onPrimaryContainer)
                }
                @OptIn(ExperimentalLayoutApi::class)
                FlowRow(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    NytheAccentPalette.entries.forEach { opt ->
                        val selected = !themeState.dynamicColorEnabled && opt == themeState.accentPalette
                        val swatchColor = paletteSwatches[opt] ?: scheme.primary
                        Surface(
                            shape = CircleShape,
                            color = if (selected) scheme.primary.copy(alpha = 0.16f) else scheme.surfaceContainerLow,
                            border = if (selected) androidx.compose.foundation.BorderStroke(1.dp, scheme.primary) else null,
                            modifier = Modifier.clip(CircleShape).clickable { onUpdateAccentPalette(opt) }
                        ) {
                            Row(Modifier.padding(horizontal = 12.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(7.dp)) {
                                Box(Modifier.size(9.dp).clip(CircleShape).background(swatchColor))
                                Text(opt.label, fontSize = 12.sp, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium, color = if (selected) scheme.primary else scheme.onSurfaceVariant, maxLines = 1)
                            }
                        }
                    }
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("Alias Note Color", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                    NythePillBadge(currentNote.label, noteTint.copy(alpha = 0.16f), noteTint)
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    NytheAliasNoteColor.entries.forEach { opt ->
                        val sw = if (isDarkTheme) opt.dark else opt.light
                        val sel = opt == currentNote
                        Box(Modifier.size(44.dp).clip(CircleShape).clickable { onUpdateAliasNoteColor(opt) }, contentAlignment = Alignment.Center) {
                            Box(
                                Modifier
                                    .size(30.dp)
                                    .clip(CircleShape)
                                    .background(sw)
                                    .border(if (sel) 2.5.dp else 1.dp, if (sel) scheme.onSurface else scheme.outlineVariant, CircleShape),
                                contentAlignment = Alignment.Center
                            ) {
                                if (sel) Icon(NytheIcons.Check, opt.label, tint = if (isDarkTheme) scheme.surface else scheme.onPrimary, modifier = Modifier.size(16.dp))
                            }
                        }
                    }
                }
            }

            NytheSettingsGroupCard {
                appearanceSwitches.forEachIndexed { idx, row ->
                    if (idx > 0) NytheGroupDivider()
                    NytheSchemaRow(row, onSwitchChange = { onSwitchChange(row.actionKey, it) })
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun DefaultRecipientPickerSheet(
    isWebSession: Boolean,
    defaultRecipient: String,
    availableRecipients: List<String>,
    recipients: List<UiRecipient>,
    onRefreshRecipients: () -> Unit,
    onSelectRecipient: (String) -> Unit,
    onAddRecipient: (email: String, onDone: (Boolean) -> Unit) -> Unit,
    onSendRecipientOtp: (recipientId: String) -> Unit,
    onVerifyRecipientOtp: (recipientId: String, otp: String, onDone: (Boolean) -> Unit) -> Unit,
    onDismiss: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalNytheSemanticColors.current

    LaunchedEffect(isWebSession) {
        if (isWebSession) onRefreshRecipients()
    }

    var newEmail by remember { mutableStateOf("") }
    val pickerState = remember(recipients, availableRecipients, newEmail) {
        uniffiPresentRecipientPickerState(recipients, availableRecipients, newEmail)
    }
    val verifiedEmails = pickerState.verifiedEmails
    val pendingRecipients = pickerState.pendingRecipients
    val emailAlreadyExists = pickerState.emailAlreadyExists

    var showAddForm by remember {
        mutableStateOf(verifiedEmails.isEmpty() && pendingRecipients.isEmpty())
    }
    var isAdding by remember { mutableStateOf(false) }
    var verifyingId by remember { mutableStateOf<String?>(null) }
    var otpByRecipient by remember { mutableStateOf<Map<String, String>>(emptyMap()) }

    val trimmedNewEmail = newEmail.trim()

    NytheSheetScaffold(
        title = "Default Recipient",
        subtitle = "Choose a verified destination address or add a new email.",
        onDismiss = onDismiss
    ) {
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            if (verifiedEmails.isNotEmpty()) {
                Surface(
                    shape = RoundedCornerShape(16.dp),
                    color = scheme.surfaceContainer,
                    border = BorderStroke(0.75.dp, scheme.outlineVariant),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(
                        Modifier.fillMaxWidth().padding(6.dp),
                        verticalArrangement = Arrangement.spacedBy(2.dp)
                    ) {
                        verifiedEmails.forEach { email ->
                            val selected = email.equals(defaultRecipient, ignoreCase = true)
                            val rowBg by animateColorAsState(
                                if (selected) scheme.primaryContainer else Color.Transparent,
                                tween(140),
                                label = "default_rec_bg"
                            )
                            Surface(
                                onClick = { onSelectRecipient(email) },
                                shape = RoundedCornerShape(12.dp),
                                color = rowBg,
                                modifier = Modifier.fillMaxWidth()
                            ) {
                                Row(
                                    Modifier.fillMaxWidth().heightIn(min = 48.dp).padding(horizontal = 14.dp, vertical = 12.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.SpaceBetween
                                ) {
                                    Text(
                                        text = email,
                                        style = MaterialTheme.typography.bodyMedium,
                                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                                        color = if (selected) scheme.onPrimaryContainer else scheme.onSurface,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                        modifier = Modifier.weight(1f)
                                    )
                                    if (selected) {
                                        Spacer(Modifier.width(8.dp))
                                        Icon(NytheIcons.Check, "Selected", tint = scheme.onPrimaryContainer, modifier = Modifier.size(18.dp))
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if (isWebSession && pendingRecipients.isNotEmpty()) {
                NytheSectionHeader("Pending OTP Verification", countBadge = pendingRecipients.size)
                pendingRecipients.forEach { rec ->
                    val otpCode = otpByRecipient[rec.id].orEmpty()
                    val busy = verifyingId == rec.id
                    NytheCard(
                        radius = 16.dp,
                        containerColor = scheme.surfaceContainer,
                        borderColor = semantics.paused.copy(alpha = 0.45f),
                        contentPadding = PaddingValues(13.dp),
                        spacing = 10.dp
                    ) {
                        Row(
                            Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Text(
                                text = rec.email,
                                style = MaterialTheme.typography.bodyMedium,
                                fontWeight = FontWeight.SemiBold,
                                color = scheme.onSurface,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f)
                            )
                            Spacer(Modifier.width(8.dp))
                            NythePillBadge("Pending OTP", semantics.pausedContainer, semantics.onPausedContainer)
                        }
                        NytheInputField(
                            value = otpCode,
                            onValueChange = { raw ->
                                otpByRecipient = otpByRecipient + (rec.id to uniffiExtractDigitsClamped(raw, 6u))
                            },
                            label = "6-Digit Verification Code",
                            placeholder = "000000",
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number)
                        )
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            NytheTonalButton(
                                text = "Resend OTP",
                                onClick = { onSendRecipientOtp(rec.id) },
                                enabled = !busy,
                                height = 42.dp,
                                modifier = Modifier.weight(1f)
                            )
                            NythePrimaryButton(
                                text = if (busy) "Verifying..." else "Verify & Use",
                                onClick = {
                                    verifyingId = rec.id
                                    onVerifyRecipientOtp(rec.id, otpCode) { ok ->
                                        verifyingId = null
                                        if (ok) {
                                            otpByRecipient = otpByRecipient - rec.id
                                            onSelectRecipient(rec.email)
                                        }
                                    }
                                },
                                enabled = !busy && uniffiIsValidSixDigitOtp(otpCode),
                                height = 42.dp,
                                modifier = Modifier.weight(1f)
                            )
                        }
                    }
                }
            }

            if (isWebSession) {
                if (!showAddForm) {
                    NytheCard(
                        radius = 16.dp,
                        containerColor = scheme.surfaceContainer,
                        borderColor = scheme.primary.copy(alpha = 0.35f),
                        onClick = { showAddForm = true },
                        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 12.dp),
                        spacing = 0.dp
                    ) {
                        Row(
                            Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp)
                        ) {
                            NytheIconBox(NytheIcons.Add, scheme.primary, scheme.primaryContainer.copy(alpha = 0.55f), 36.dp)
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text("Add New Recipient Email", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                                Text("Verify a new inbox via 6-digit OTP", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                            }
                            Icon(NytheIcons.ChevronRight, "Add New Recipient", tint = scheme.primary, modifier = Modifier.size(18.dp))
                        }
                    }
                }

                AnimatedVisibility(visible = showAddForm) {
                    NytheCard(
                        radius = 16.dp,
                        containerColor = scheme.surfaceContainer,
                        borderColor = scheme.primary.copy(alpha = 0.45f),
                        contentPadding = PaddingValues(14.dp),
                        spacing = 10.dp
                    ) {
                        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text("Add New Recipient Email", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                            Text("MailX sends a 6-digit OTP code to verify inbox ownership.", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                        }
                        NytheInputField(
                            value = newEmail,
                            onValueChange = { newEmail = it },
                            label = "New Email Address",
                            placeholder = "example@proton.me",
                            isError = emailAlreadyExists,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email)
                        )
                        if (emailAlreadyExists) {
                            Text("This address is already on your account.", style = MaterialTheme.typography.bodySmall, color = scheme.error)
                        }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            if (verifiedEmails.isNotEmpty() || pendingRecipients.isNotEmpty()) {
                                NytheTonalButton(
                                    text = "Cancel",
                                    onClick = {
                                        showAddForm = false
                                        newEmail = ""
                                    },
                                    enabled = !isAdding,
                                    height = 44.dp,
                                    modifier = Modifier.weight(1f)
                                )
                            }
                            NythePrimaryButton(
                                text = if (isAdding) "Sending..." else "Send OTP",
                                onClick = {
                                    isAdding = true
                                    onAddRecipient(trimmedNewEmail) { ok ->
                                        isAdding = false
                                        if (ok) {
                                            newEmail = ""
                                            showAddForm = false
                                        }
                                    }
                                },
                                enabled = !isAdding && !emailAlreadyExists && uniffiIsValidEmailInput(trimmedNewEmail),
                                height = 44.dp,
                                modifier = Modifier.weight(1f)
                            )
                        }
                    }
                }
            }
        }
    }
}
