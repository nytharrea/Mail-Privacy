package dev.nythe.app.ui.screens

import android.os.Build
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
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
    var activeDialog by remember { mutableStateOf<String?>(null) }

    val supportsDynamic = Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
    val colorModes = remember { uniffiDarkModeOptions().map { it.code to it.label } }
    val labels = remember(themeState.darkModeMode, themeState.expressiveMotionEnabled, themeState.reducedMotionEnabled, isWebSession, baseUrl) {
        uniffiPresentSettingsLabels(themeState.darkModeMode, themeState.expressiveMotionEnabled, themeState.reducedMotionEnabled, isWebSession, baseUrl)
    }
    val schema = remember(defaultsState, themeState, isWebSession, supportsDynamic, biometricEnabled, aliasSearchEnabled, baseUrl) {
        uniffiPresentSettingsSchema(defaultsState, themeState, isWebSession, supportsDynamic, biometricEnabled, aliasSearchEnabled, baseUrl)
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
                Text(schema.footerLine, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center)
            }
        }
    }

    when (activeDialog) {
        "default_domain" -> NytheOptionPickerDialog("Default Domain", "Choose the default domain for newly created aliases.", defaultsState.availableDomains.map { it to "@$it" }, defaultsState.defaultDomain, { onUpdateDefaultDomain(it); activeDialog = null }, { activeDialog = null })
        "default_recipient" -> if (defaultsState.availableRecipients.isNotEmpty()) {
            NytheOptionPickerDialog("Default Recipient", "Choose the verified destination address for newly created aliases.", defaultsState.availableRecipients.map { it to it }, defaultsState.defaultRecipient, { onUpdateDefaultRecipient(it); activeDialog = null }, { activeDialog = null })
        } else {
            var customRec by remember { mutableStateOf(defaultsState.defaultRecipient) }
            NytheModernDialog("Default Recipient", "Enter the default forwarding destination address.", NytheIcons.Inbox, confirmText = "Save", onConfirm = { activeDialog = null; if (customRec.isNotBlank()) onUpdateDefaultRecipient(customRec.trim()) }, onDismiss = { activeDialog = null }) {
                NytheInputField(customRec, { customRec = it }, label = "Recipient Email Address")
            }
        }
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
                    shape = RoundedCornerShape(12.dp),
                    color = scheme.surfaceContainerLow,
                    border = androidx.compose.foundation.BorderStroke(0.75.dp, scheme.outlineVariant.copy(alpha = 0.7f)),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Row(
                        Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Box(Modifier.size(8.dp).clip(CircleShape).background(semantics.statusActive))
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(
                                buildAnnotatedString {
                                    withStyle(SpanStyle(scheme.onSurface, 13.5.sp, FontWeight.SemiBold, fontFamily = FontFamily.Monospace)) { append("flight.booking") }
                                    withStyle(SpanStyle(scheme.primary.copy(alpha = 0.88f), 12.5.sp, FontWeight.Medium, fontFamily = FontFamily.Monospace)) { append("@nythe.net") }
                                },
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            Surface(shape = RoundedCornerShape(6.dp), color = noteTint.copy(alpha = 0.16f)) {
                                Text("Travel · ${currentNote.label} note", fontSize = 11.5.sp, fontWeight = FontWeight.Medium, color = noteTint, modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp))
                            }
                        }
                        Text("14", style = NytheMonoCounterStyle, color = scheme.onSurfaceVariant)
                        Box(
                            Modifier.size(32.dp).clip(CircleShape).background(scheme.primaryContainer.copy(alpha = 0.45f)),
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
                Row(
                    Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    NytheAccentPalette.entries.forEach { opt ->
                        val selected = !themeState.dynamicColorEnabled && opt == themeState.accentPalette
                        val swatchColor = paletteSwatches[opt] ?: scheme.primary
                        FilterChip(
                            selected = selected,
                            onClick = { onUpdateAccentPalette(opt) },
                            shape = RoundedCornerShape(10.dp),
                            leadingIcon = {
                                Box(Modifier.size(10.dp).clip(CircleShape).background(swatchColor))
                            },
                            label = { Text(opt.label, fontSize = 12.sp, maxLines = 1) }
                        )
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
