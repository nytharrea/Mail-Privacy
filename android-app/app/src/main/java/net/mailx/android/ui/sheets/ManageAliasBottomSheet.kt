package net.mailx.android.ui.sheets

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedVisibility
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
import net.mailx.android.ui.components.*
import net.mailx.android.ui.model.*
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
    val permLauncher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) watchScope.launch { if (onToggleWatched(true)) isWatched = true }
    }
    fun toggleWatch(enabled: Boolean) {
        if (enabled && Build.VERSION.SDK_INT >= 33 && context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            permLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        } else watchScope.launch { if (onToggleWatched(enabled)) isWatched = enabled }
    }

    var showNato by remember { mutableStateOf(false) }
    var editingField by remember { mutableStateOf<String?>(null) }
    var showPauseDialog by remember { mutableStateOf(false) }

    MailxSheetScaffold(
        title = "Alias Inspector",
        onDismiss = onDismiss,
        trailingHeaderContent = {
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                IconButton(onClick = { showNato = !showNato }, modifier = Modifier.size(48.dp)) {
                    Icon(MailxIcons.Info, "NATO Phonetic Spelling", tint = if (showNato) scheme.primary else scheme.onSurfaceVariant, modifier = Modifier.size(19.dp))
                }
                IconButton(onClick = { onTogglePinned(!alias.pinned) }, modifier = Modifier.size(48.dp)) {
                    Icon(MailxIcons.Pin, if (alias.pinned) "Unpin Alias" else "Pin Alias", tint = if (alias.pinned) semantics.paused else scheme.onSurfaceVariant, modifier = Modifier.size(19.dp))
                }
            }
        }
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            MailxCard(radius = 18.dp, contentPadding = PaddingValues(16.dp), spacing = 12.dp) {
                SelectionContainer {
                    Text(alias.name, fontSize = 15.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
                }
                if (alias.deletedAt.isNotBlank()) {
                    Surface(shape = CircleShape, color = scheme.surfaceContainerHigh, modifier = Modifier.align(Alignment.CenterHorizontally)) {
                        Text("In Trash · Deleted ${formatIsoDateShort(alias.deletedAt)}", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp))
                    }
                } else if (alias.isPaused) {
                    Surface(shape = CircleShape, color = semantics.pausedContainer, modifier = Modifier.align(Alignment.CenterHorizontally)) {
                        Text("Paused until ${formatIsoDateShort(alias.pausedUntil)}", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = semantics.onPausedContainer, modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp))
                    }
                }
                AnimatedVisibility(visible = showNato) {
                    val pairs = remember(alias.name) { NatoPhoneticHelper.toPhoneticPairs(alias.name) }
                    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        pairs.forEachIndexed { idx, (ch, word) ->
                            Surface(shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh) {
                                Column(Modifier.padding(horizontal = 9.dp, vertical = 6.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                                    Text(ch, fontSize = 13.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.primary)
                                    Text("${idx + 1}.$word", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                                }
                            }
                        }
                    }
                }
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                    MailxActivityRing(alias.forwards, alias.replies, alias.sends, alias.blocks, alias.enabled && alias.deletedAt.isBlank(), size = 64.dp, strokeWidth = 6.dp)
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        MailxTelemetryBar(alias.forwards, alias.replies, alias.sends, alias.blocks)
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                            StatLegend(MailxIcons.Inbox, semantics.forwarded, "${alias.forwards} fwd")
                            StatLegend(MailxIcons.Reply, semantics.relay, "${alias.replies} rep")
                            StatLegend(MailxIcons.Forward, scheme.secondary, "${alias.sends} sent")
                            StatLegend(MailxIcons.Ban, scheme.error, "${alias.blocks} blk")
                        }
                    }
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    MailxTonalButton(
                        text = if (alias.wildcard) "Wildcard" else "Copy",
                        icon = if (alias.wildcard) MailxIcons.Wildcard else MailxIcons.Copy,
                        accentColor = semantics.relay,
                        onClick = { if (alias.wildcard) onOpenWildcardGenerator() else copyToClipboard(context, "Mailx Alias", alias.name) },
                        modifier = Modifier.weight(1f), height = 48.dp
                    )
                    if (alias.deletedAt.isBlank()) {
                        MailxPrimaryButton("Send Email", onOpenSendFromAlias, Modifier.weight(1f), MailxIcons.Forward, height = 48.dp)
                    }
                }
            }

            MailxSectionHeader("Routing & Controls")
            MailxSettingsGroupCard {
                if (alias.deletedAt.isNotBlank()) {
                    MailxSectionRow("Restore Deleted Alias", if (isWebSession) "Restore from Trash and resume forwarding" else "Requires Email or Passkey web session", MailxIcons.Refresh, accentColor = semantics.forwarded, enabled = isWebSession, grouped = true, onClick = if (isWebSession) onRestoreAlias else null)
                    if (alias.isCustomDomain) {
                        MailxGroupDivider()
                        MailxSectionRow("Permanently Forget", if (isWebSession) "Completely erase this custom-domain alias" else "Requires Email or Passkey web session", MailxIcons.Trash, accentColor = scheme.error, enabled = isWebSession, grouped = true, onClick = if (isWebSession) onForgetAlias else null)
                    }
                } else {
                    MailxSectionRow(if (alias.enabled) "Forwarding Active" else "Forwarding Disabled", "Toggle incoming email forwarding for this alias", MailxIcons.CheckCircle, iconTint = semantics.forwarded, showSwitch = true, switchChecked = alias.enabled, onSwitchChange = onToggleEnabled, grouped = true)
                    if (isWebSession) {
                        MailxGroupDivider()
                        MailxSectionRow(
                            title = if (alias.isPaused) "Resume Alias" else "Snooze / Pause Temporarily",
                            description = if (alias.isPaused) "Paused until ${formatIsoDateShort(alias.pausedUntil)} · Tap to resume" else "Pause incoming forwards for 1-10 hours, days, or weeks",
                            startIcon = if (alias.isPaused) MailxIcons.Play else MailxIcons.Pause,
                            iconTint = semantics.paused, grouped = true,
                            onClick = { if (alias.isPaused) onUnpauseAlias() else showPauseDialog = true }
                        )
                    }
                    MailxGroupDivider()
                    MailxSectionRow("Watch Alias Activity", "Notify when the forwarded-email counter increases (up to 25 aliases)", MailxIcons.Bell, showSwitch = true, switchChecked = isWatched, onSwitchChange = ::toggleWatch, grouped = true)
                    MailxGroupDivider()
                    MailxSectionRow("Pin to Top", "Keep this alias in Overview Quick Access and at the top of lists", MailxIcons.Pin, iconTint = semantics.paused, showSwitch = true, switchChecked = alias.pinned, onSwitchChange = onTogglePinned, grouped = true)
                }
            }

            MailxSectionHeader("Metadata & Destinations")
            MailxSettingsGroupCard {
                MailxSectionRow("Description / Note", alias.description.ifBlank { "No description set" }, MailxIcons.Notes, iconTint = semantics.relay, endIcon = MailxIcons.Edit, grouped = true) { editingField = "description" }
                MailxGroupDivider()
                MailxSectionRow("Target Recipients", alias.recipients.ifBlank { "Default account recipient" }, MailxIcons.Inbox, iconTint = semantics.forwarded, endIcon = MailxIcons.Edit, grouped = true) { editingField = "recipients" }
                MailxGroupDivider()
                MailxSectionRow("Sender Display Name", alias.fromName.ifBlank { "Uses alias address" }, MailxIcons.User, iconTint = scheme.secondary, endIcon = MailxIcons.Edit, grouped = true) { editingField = "from_name" }
                MailxGroupDivider()
                MailxSectionRow("Timestamps", "Created ${formatIsoDateShort(alias.createdAt)} · Updated ${formatIsoDateShort(alias.updatedAt)}", MailxIcons.Clock, iconTint = scheme.onSurfaceVariant, grouped = true)
            }

            if (alias.deletedAt.isBlank()) {
                MailxSettingsGroupCard {
                    MailxSectionRow("Move to Trash", "Reject incoming mail (restorable for 90 days)", MailxIcons.Trash, accentColor = scheme.error, grouped = true, onClick = onRequestDelete)
                    if (alias.isCustomDomain && isWebSession) {
                        MailxGroupDivider()
                        MailxSectionRow("Permanently Forget", "Immediately purge this custom-domain alias", MailxIcons.Trash, accentColor = scheme.error, grouped = true, onClick = onForgetAlias)
                    }
                }
            }
        }
    }

    if (showPauseDialog) {
        var durationVal by remember { mutableIntStateOf(1) }
        var durationUnit by remember { mutableStateOf("days") }
        val units = listOf("hours" to "Hours", "days" to "Days", "weeks" to "Weeks")
        MailxModernDialog("Snooze Alias", "How long should incoming forwards be paused?", MailxIcons.Pause, semantics.paused, "Pause Alias", onConfirm = { showPauseDialog = false; onPauseAlias(durationVal, durationUnit) }, onDismiss = { showPauseDialog = false }) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Duration: $durationVal", style = MaterialTheme.typography.titleSmall, color = scheme.onSurface)
                Slider(durationVal.toFloat(), { durationVal = it.toInt().coerceIn(1, 10) }, valueRange = 1f..10f, steps = 8, modifier = Modifier.width(180.dp))
            }
            MailxSegmentedControl(units.map { it.second }, units.indexOfFirst { it.first == durationUnit }.coerceAtLeast(0), { durationUnit = units[it].first }, compact = true)
        }
    }

    editingField?.let { field ->
        var textVal by remember(field, alias) { mutableStateOf(when (field) { "description" -> alias.description; "from_name" -> alias.fromName; "recipients" -> alias.recipients; else -> "" }) }
        MailxModernDialog(
            title = when (field) { "description" -> "Edit Description"; "from_name" -> "Edit Sender Name"; else -> "Edit Recipients" },
            icon = MailxIcons.Edit, confirmText = "Save",
            onConfirm = {
                editingField = null
                onUpdateMetadata(if (field == "description") textVal.trim() else alias.description, if (field == "from_name") textVal.trim() else alias.fromName, if (field == "recipients") textVal.trim() else alias.recipients)
            },
            onDismiss = { editingField = null }
        ) {
            if (field == "recipients" && availableRecipients.isNotEmpty()) {
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    availableRecipients.forEach { rec ->
                        val list = textVal.split(",").map { it.trim() }.filter { it.isNotEmpty() }
                        val sel = rec in list
                        FilterChip(sel, onClick = {
                            val m = list.toMutableList()
                            if (sel) { if (m.size > 1) m.remove(rec) } else m.add(rec)
                            textVal = m.joinToString(",")
                        }, shape = RoundedCornerShape(10.dp), label = { Text(rec, fontSize = 12.sp) })
                    }
                }
            }
            MailxInputField(textVal, { textVal = it }, singleLine = field != "description", minLines = if (field == "description") 3 else 1)
        }
    }
}

@Composable
private fun StatLegend(icon: ImageVector, tint: Color, text: String) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        Icon(icon, null, tint = tint, modifier = Modifier.size(13.dp))
        Text(text, fontSize = 12.sp, fontWeight = FontWeight.Medium, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}
