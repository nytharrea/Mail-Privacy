package net.mailx.android.ui.sheets

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.BorderStroke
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch
import net.mailx.android.ui.components.MailxActivityRing
import net.mailx.android.ui.components.MailxGroupDivider
import net.mailx.android.ui.components.MailxModernDialog
import net.mailx.android.ui.components.MailxPrimaryButton
import net.mailx.android.ui.components.MailxSectionHeader
import net.mailx.android.ui.components.MailxSectionRow
import net.mailx.android.ui.components.MailxSegmentedControl
import net.mailx.android.ui.components.MailxSettingsGroupCard
import net.mailx.android.ui.components.MailxSheetScaffold
import net.mailx.android.ui.components.MailxTelemetryBar
import net.mailx.android.ui.components.MailxTonalButton
import net.mailx.android.ui.components.mailxTextFieldColors
import net.mailx.android.ui.model.NatoPhoneticHelper
import net.mailx.android.ui.model.UiAlias
import net.mailx.android.ui.model.copyToClipboard
import net.mailx.android.ui.model.formatIsoDateShort
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.MailxIcons

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ManageAliasBottomSheet(
    alias: UiAlias,
    isWebSession: Boolean = true,
    availableRecipients: List<String>,
    onDismiss: () -> Unit,
    onToggleEnabled: (Boolean) -> Unit,
    onTogglePinned: (Boolean) -> Unit,
    watched: Boolean = false,
    onToggleWatched: suspend (Boolean) -> Boolean = { false },
    onUpdateMetadata: (description: String, fromName: String, recipients: String) -> Unit,
    onPauseAlias: (value: Int, unit: String) -> Unit = { _, _ -> },
    onUnpauseAlias: () -> Unit = {},
    onRestoreAlias: () -> Unit = {},
    onForgetAlias: () -> Unit = {},
    onOpenSendFromAlias: () -> Unit,
    onOpenWildcardGenerator: () -> Unit,
    onRequestDelete: () -> Unit
) {
    val context = LocalContext.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalMailxSemanticColors.current

    var isWatched by remember(alias.id) { mutableStateOf(watched) }
    val watchScope = rememberCoroutineScope()
    val permissionLauncher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) watchScope.launch {
            if (onToggleWatched(true)) isWatched = true
        }
    }
    fun toggleWatch(enabled: Boolean) {
        if (enabled && Build.VERSION.SDK_INT >= 33 &&
            context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            permissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        } else {
            watchScope.launch {
                if (onToggleWatched(enabled)) isWatched = enabled
            }
        }
    }

    var showNato by remember { mutableStateOf(false) }
    var editingField by remember { mutableStateOf<String?>(null) }
    var showPauseDialog by remember { mutableStateOf(false) }

    MailxSheetScaffold(
        title = "Alias Inspector",
        onDismiss = onDismiss,
        trailingHeaderContent = {
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                IconButton(
                    onClick = { showNato = !showNato },
                    modifier = Modifier.size(48.dp)
                ) {
                    Icon(
                        imageVector = MailxIcons.Info,
                        contentDescription = "NATO Phonetic Spelling",
                        tint = if (showNato) scheme.primary else scheme.onSurfaceVariant,
                        modifier = Modifier.size(19.dp)
                    )
                }
                IconButton(
                    onClick = { onTogglePinned(!alias.pinned) },
                    modifier = Modifier.size(48.dp)
                ) {
                    Icon(
                        imageVector = MailxIcons.Pin,
                        contentDescription = if (alias.pinned) "Unpin Alias" else "Pin Alias",
                        tint = if (alias.pinned) semantics.paused else scheme.onSurfaceVariant,
                        modifier = Modifier.size(19.dp)
                    )
                }
            }
        }
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Surface(
                shape = RoundedCornerShape(18.dp),
                color = scheme.surfaceContainer,
                border = BorderStroke(0.75.dp, scheme.outlineVariant),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(
                    modifier = Modifier.padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    SelectionContainer {
                        Text(
                            text = alias.name,
                            fontSize = 15.sp,
                            fontFamily = FontFamily.Monospace,
                            fontWeight = FontWeight.SemiBold,
                            color = scheme.onSurface,
                            textAlign = TextAlign.Center,
                            modifier = Modifier.fillMaxWidth()
                        )
                    }

                    if (alias.isPaused) {
                        Surface(
                            shape = CircleShape,
                            color = semantics.pausedContainer,
                            modifier = Modifier.align(Alignment.CenterHorizontally)
                        ) {
                            Text(
                                text = "Paused until ${formatIsoDateShort(alias.pausedUntil)}",
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = semantics.onPausedContainer,
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp)
                            )
                        }
                    }

                    AnimatedVisibility(visible = showNato) {
                        val pairs = remember(alias.name) { NatoPhoneticHelper.toPhoneticPairs(alias.name) }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            pairs.forEachIndexed { idx, (ch, word) ->
                                Surface(
                                    shape = RoundedCornerShape(10.dp),
                                    color = scheme.surfaceContainerHigh
                                ) {
                                    Column(
                                        modifier = Modifier.padding(horizontal = 9.dp, vertical = 6.dp),
                                        horizontalAlignment = Alignment.CenterHorizontally
                                    ) {
                                        Text(
                                            text = ch,
                                            fontSize = 13.sp,
                                            fontFamily = FontFamily.Monospace,
                                            fontWeight = FontWeight.Bold,
                                            color = scheme.primary
                                        )
                                        Text(
                                            text = "${idx + 1}.$word",
                                            fontSize = 12.sp,
                                            color = scheme.onSurfaceVariant
                                        )
                                    }
                                }
                            }
                        }
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(14.dp)
                    ) {
                        MailxActivityRing(
                            forwards = alias.forwards,
                            replies = alias.replies,
                            sends = alias.sends,
                            blocks = alias.blocks,
                            enabled = alias.enabled,
                            size = 64.dp,
                            strokeWidth = 6.dp
                        )

                        Column(
                            modifier = Modifier.weight(1f),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            MailxTelemetryBar(
                                forwards = alias.forwards,
                                replies = alias.replies,
                                sends = alias.sends,
                                blocks = alias.blocks
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                ManageAliasStatLegendRow(
                                    icon = MailxIcons.Inbox,
                                    tint = semantics.forwarded,
                                    text = "${alias.forwards} fwd"
                                )
                                ManageAliasStatLegendRow(
                                    icon = MailxIcons.Reply,
                                    tint = semantics.relay,
                                    text = "${alias.replies} rep"
                                )
                                ManageAliasStatLegendRow(
                                    icon = MailxIcons.Forward,
                                    tint = scheme.secondary,
                                    text = "${alias.sends} sent"
                                )
                                ManageAliasStatLegendRow(
                                    icon = MailxIcons.Ban,
                                    tint = scheme.error,
                                    text = "${alias.blocks} blk"
                                )
                            }
                        }
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        MailxTonalButton(
                            text = if (alias.wildcard) "Wildcard" else "Copy",
                            icon = if (alias.wildcard) MailxIcons.Wildcard else MailxIcons.Copy,
                            accentColor = semantics.relay,
                            onClick = {
                                if (alias.wildcard) {
                                    onOpenWildcardGenerator()
                                } else {
                                    copyToClipboard(context, "Mailx Alias", alias.name)
                                }
                            },
                            modifier = Modifier.weight(1f),
                            height = 48.dp
                        )

                        MailxPrimaryButton(
                            text = "Send Email",
                            icon = MailxIcons.Forward,
                            onClick = onOpenSendFromAlias,
                            modifier = Modifier.weight(1f),
                            height = 48.dp
                        )
                    }
                }
            }

            MailxSectionHeader(title = "Routing & Controls")

            MailxSettingsGroupCard {
                if (alias.deletedAt.isNotBlank()) {
                    MailxSectionRow(
                        title = "Restore Deleted Alias",
                        description = if (isWebSession) {
                            "Restore from Trash and resume forwarding"
                        } else {
                            "Requires Email or Passkey web session"
                        },
                        startIcon = MailxIcons.Refresh,
                        accentColor = semantics.forwarded,
                        enabled = isWebSession,
                        grouped = true,
                        onClick = if (isWebSession) onRestoreAlias else null
                    )
                    if (alias.isCustomDomain) {
                        MailxGroupDivider()
                        MailxSectionRow(
                            title = "Permanently Forget",
                            description = if (isWebSession) {
                                "Completely erase this custom-domain alias"
                            } else {
                                "Requires Email or Passkey web session"
                            },
                            startIcon = MailxIcons.Trash,
                            accentColor = scheme.error,
                            enabled = isWebSession,
                            grouped = true,
                            onClick = if (isWebSession) onForgetAlias else null
                        )
                    }
                } else {
                    MailxSectionRow(
                        title = if (alias.enabled) "Forwarding Active" else "Forwarding Disabled",
                        description = "Toggle incoming email forwarding for this alias",
                        startIcon = MailxIcons.CheckCircle,
                        iconTint = semantics.forwarded,
                        showSwitch = true,
                        switchChecked = alias.enabled,
                        onSwitchChange = onToggleEnabled,
                        grouped = true
                    )

                    if (isWebSession) {
                        MailxGroupDivider()
                        MailxSectionRow(
                            title = if (alias.isPaused) "Resume Alias" else "Snooze / Pause Temporarily",
                            description = if (alias.isPaused) {
                                "Paused until ${formatIsoDateShort(alias.pausedUntil)} · Tap to resume"
                            } else {
                                "Pause incoming forwards for 1-10 hours, days, or weeks"
                            },
                            startIcon = if (alias.isPaused) MailxIcons.Play else MailxIcons.Pause,
                            iconTint = semantics.paused,
                            grouped = true,
                            onClick = {
                                if (alias.isPaused) {
                                    onUnpauseAlias()
                                } else {
                                    showPauseDialog = true
                                }
                            }
                        )
                    }

                    MailxGroupDivider()
                    MailxSectionRow(
                        title = "Watch Alias Activity",
                        description = "Notify when the forwarded-email counter increases (up to 25 aliases)",
                        startIcon = MailxIcons.Bell,
                        showSwitch = true,
                        switchChecked = isWatched,
                        onSwitchChange = ::toggleWatch,
                        grouped = true
                    )

                    MailxGroupDivider()
                    MailxSectionRow(
                        title = "Pin to Top",
                        description = "Keep this alias in Overview Quick Access and at the top of lists",
                        startIcon = MailxIcons.Pin,
                        iconTint = semantics.paused,
                        showSwitch = true,
                        switchChecked = alias.pinned,
                        onSwitchChange = onTogglePinned,
                        grouped = true
                    )
                }
            }

            MailxSectionHeader(title = "Metadata & Destinations")

            MailxSettingsGroupCard {
                MailxSectionRow(
                    title = "Description / Note",
                    description = alias.description.ifBlank { "No description set" },
                    startIcon = MailxIcons.Notes,
                    iconTint = semantics.relay,
                    endIcon = MailxIcons.Edit,
                    grouped = true,
                    onClick = { editingField = "description" }
                )

                MailxGroupDivider()
                MailxSectionRow(
                    title = "Target Recipients",
                    description = alias.recipients.ifBlank { "Default account recipient" },
                    startIcon = MailxIcons.Inbox,
                    iconTint = semantics.forwarded,
                    endIcon = MailxIcons.Edit,
                    grouped = true,
                    onClick = { editingField = "recipients" }
                )

                MailxGroupDivider()
                MailxSectionRow(
                    title = "Sender Display Name",
                    description = alias.fromName.ifBlank { "Uses alias address" },
                    startIcon = MailxIcons.User,
                    iconTint = scheme.secondary,
                    endIcon = MailxIcons.Edit,
                    grouped = true,
                    onClick = { editingField = "from_name" }
                )

                MailxGroupDivider()
                MailxSectionRow(
                    title = "Timestamps",
                    description = "Created ${formatIsoDateShort(alias.createdAt)} · Updated ${formatIsoDateShort(alias.updatedAt)}",
                    startIcon = MailxIcons.Clock,
                    iconTint = scheme.onSurfaceVariant,
                    grouped = true
                )
            }

            if (alias.deletedAt.isBlank()) {
                MailxSettingsGroupCard {
                    MailxSectionRow(
                        title = "Move to Trash",
                        description = "Reject incoming mail (restorable for 90 days)",
                        startIcon = MailxIcons.Trash,
                        accentColor = scheme.error,
                        grouped = true,
                        onClick = onRequestDelete
                    )
                    if (alias.isCustomDomain && isWebSession) {
                        MailxGroupDivider()
                        MailxSectionRow(
                            title = "Permanently Forget",
                            description = "Immediately purge this custom-domain alias",
                            startIcon = MailxIcons.Trash,
                            accentColor = scheme.error,
                            grouped = true,
                            onClick = onForgetAlias
                        )
                    }
                }
            }
        }
    }

    if (showPauseDialog) {
        var durationVal by remember { mutableIntStateOf(1) }
        var durationUnit by remember { mutableStateOf("days") }
        val units = listOf(
            "hours" to "Hours",
            "days" to "Days",
            "weeks" to "Weeks"
        )
        val unitIdx = units.indexOfFirst { it.first == durationUnit }.coerceAtLeast(0)

        MailxModernDialog(
            title = "Snooze Alias",
            subtitle = "How long should incoming forwards be paused?",
            icon = MailxIcons.Pause,
            iconTint = semantics.paused,
            confirmText = "Pause Alias",
            onConfirm = {
                showPauseDialog = false
                onPauseAlias(durationVal, durationUnit)
            },
            onDismiss = { showPauseDialog = false }
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    text = "Duration: $durationVal",
                    style = MaterialTheme.typography.titleSmall,
                    color = scheme.onSurface
                )
                Slider(
                    value = durationVal.toFloat(),
                    onValueChange = { durationVal = it.toInt().coerceIn(1, 10) },
                    valueRange = 1f..10f,
                    steps = 8,
                    modifier = Modifier.width(180.dp)
                )
            }

            MailxSegmentedControl(
                options = units.map { it.second },
                selectedIndex = unitIdx,
                onSelect = { idx -> durationUnit = units[idx].first },
                compact = true
            )
        }
    }

    editingField?.let { field ->
        var textVal by remember(field, alias) {
            mutableStateOf(
                when (field) {
                    "description" -> alias.description
                    "from_name" -> alias.fromName
                    "recipients" -> alias.recipients
                    else -> ""
                }
            )
        }
        MailxModernDialog(
            title = when (field) {
                "description" -> "Edit Description"
                "from_name" -> "Edit Sender Name"
                else -> "Edit Recipients"
            },
            icon = MailxIcons.Edit,
            confirmText = "Save",
            onConfirm = {
                val d = if (field == "description") textVal.trim() else alias.description
                val f = if (field == "from_name") textVal.trim() else alias.fromName
                val r = if (field == "recipients") textVal.trim() else alias.recipients
                editingField = null
                onUpdateMetadata(d, f, r)
            },
            onDismiss = { editingField = null }
        ) {
            if (field == "recipients" && availableRecipients.isNotEmpty()) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    availableRecipients.forEach { rec ->
                        val list = textVal.split(",").map { it.trim() }.filter { it.isNotEmpty() }
                        val selected = list.contains(rec)
                        FilterChip(
                            selected = selected,
                            onClick = {
                                val m = list.toMutableList()
                                if (selected) {
                                    if (m.size > 1) m.remove(rec)
                                } else {
                                    m.add(rec)
                                }
                                textVal = m.joinToString(",")
                            },
                            shape = RoundedCornerShape(10.dp),
                            label = { Text(rec, fontSize = 12.sp) }
                        )
                    }
                }
            }
            OutlinedTextField(
                value = textVal,
                onValueChange = { textVal = it },
                singleLine = field != "description",
                minLines = if (field == "description") 3 else 1,
                shape = RoundedCornerShape(14.dp),
                colors = mailxTextFieldColors(),
                modifier = Modifier.fillMaxWidth()
            )
        }
    }
}

@Composable
private fun ManageAliasStatLegendRow(
    icon: ImageVector,
    tint: Color,
    text: String
) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = tint,
            modifier = Modifier.size(13.dp)
        )
        Text(
            text = text,
            fontSize = 12.sp,
            fontWeight = FontWeight.Medium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}
