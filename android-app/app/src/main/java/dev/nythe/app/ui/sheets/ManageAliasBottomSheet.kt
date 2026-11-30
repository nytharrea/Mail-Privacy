package dev.nythe.app.ui.sheets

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
import dev.nythe.app.core.uniffi.*
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.*
import dev.nythe.app.ui.theme.LocalNytheSemanticColors
import dev.nythe.app.ui.theme.NytheIcons
import kotlinx.coroutines.launch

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
    onUpdateMetadata: (String, String, String) -> Unit,
    onPauseAlias: (Int, String) -> Unit = { _, _ -> },
    onUnpauseAlias: () -> Unit = {},
    onRestoreAlias: () -> Unit = {},
    onForgetAlias: () -> Unit = {},
    onOpenSendFromAlias: () -> Unit,
    onOpenWildcardGenerator: () -> Unit,
    onRequestDelete: () -> Unit
) {
    val context = LocalContext.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalNytheSemanticColors.current
    var isWatched by remember(alias.id, watched) { mutableStateOf(watched) }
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
    val schema = remember(alias, isWebSession, isWatched) { uniffiPresentManageAliasSheet(alias, isWebSession, isWatched) }

    fun onRowAction(key: String) = when (key) {
        "restore" -> onRestoreAlias()
        "forget" -> onForgetAlias()
        "pause" -> showPauseDialog = true
        "unpause" -> onUnpauseAlias()
        "edit_description" -> editingField = "description"
        "edit_recipients" -> editingField = "recipients"
        "edit_from_name" -> editingField = "from_name"
        "delete" -> onRequestDelete()
        else -> Unit
    }

    fun onRowSwitch(key: String, checked: Boolean) = when (key) {
        "toggle_enabled" -> onToggleEnabled(checked)
        "toggle_watch" -> toggleWatch(checked)
        "toggle_pinned" -> onTogglePinned(checked)
        else -> Unit
    }

    NytheSheetScaffold("Alias Inspector", onDismiss = onDismiss, trailingHeaderContent = {
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            IconButton(onClick = { showNato = !showNato }, modifier = Modifier.size(48.dp)) { Icon(NytheIcons.Info, "NATO Phonetic Spelling", tint = if (showNato) scheme.primary else scheme.onSurfaceVariant, modifier = Modifier.size(19.dp)) }
            IconButton(onClick = { onTogglePinned(!alias.pinned) }, modifier = Modifier.size(48.dp)) { Icon(NytheIcons.Pin, if (alias.pinned) "Unpin Alias" else "Pin Alias", tint = if (alias.pinned) semantics.paused else scheme.onSurfaceVariant, modifier = Modifier.size(19.dp)) }
        }
    }) {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            NytheCard(radius = 18.dp, contentPadding = PaddingValues(16.dp), spacing = 12.dp) {
                SelectionContainer { Text(alias.name, fontSize = 15.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth()) }
                schema.statusPillText?.let { pill ->
                    val bg = if (schema.statusPillTone == "paused") semantics.pausedContainer else scheme.surfaceContainerHigh
                    val fg = if (schema.statusPillTone == "paused") semantics.onPausedContainer else scheme.onSurfaceVariant
                    Surface(shape = CircleShape, color = bg, modifier = Modifier.align(Alignment.CenterHorizontally)) {
                        Text(pill, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = fg, modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp))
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
                    NytheActivityRing(alias.forwards, alias.replies, alias.sends, alias.blocks, alias.enabled && alias.deletedAt.isBlank(), 64.dp, 6.dp)
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        NytheTelemetryBar(alias.forwards, alias.replies, alias.sends, alias.blocks)
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                            StatLegend(NytheIcons.Inbox, semantics.forwarded, "${alias.forwards} fwd")
                            StatLegend(NytheIcons.Reply, semantics.relay, "${alias.replies} rep")
                            StatLegend(NytheIcons.Forward, scheme.secondary, "${alias.sends} sent")
                            StatLegend(NytheIcons.Ban, scheme.error, "${alias.blocks} blk")
                        }
                    }
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    NytheTonalButton(if (alias.wildcard) "Wildcard" else "Copy", { if (alias.wildcard) onOpenWildcardGenerator() else copyToClipboard(context, "Nythe Alias", alias.name) }, Modifier.weight(1f), if (alias.wildcard) NytheIcons.Wildcard else NytheIcons.Copy, accentColor = semantics.relay)
                    if (alias.deletedAt.isBlank()) NythePrimaryButton("Send Email", onOpenSendFromAlias, Modifier.weight(1f), NytheIcons.Forward)
                }
            }

            NytheSectionHeader("Routing & Controls")
            NytheSettingsGroupCard {
                schema.controlRows.forEachIndexed { idx, row ->
                    if (idx > 0) NytheGroupDivider()
                    NytheSchemaRow(row, onSwitchChange = { onRowSwitch(row.actionKey, it) }, onClick = { onRowAction(row.actionKey) })
                }
            }

            NytheSectionHeader("Metadata & Destinations")
            NytheSettingsGroupCard {
                schema.metadataRows.forEachIndexed { idx, row ->
                    if (idx > 0) NytheGroupDivider()
                    NytheSchemaRow(row, onClick = if (row.actionKey != "timestamps") ({ onRowAction(row.actionKey) }) else null)
                }
            }

            if (schema.dangerRows.isNotEmpty()) {
                NytheSettingsGroupCard {
                    schema.dangerRows.forEachIndexed { idx, row ->
                        if (idx > 0) NytheGroupDivider()
                        NytheSchemaRow(row, onClick = { onRowAction(row.actionKey) })
                    }
                }
            }
        }
    }

    if (showPauseDialog) {
        val units = remember { uniffiPauseDurationUnits() }
        var durationVal by remember { mutableIntStateOf(1) }
        var durationUnit by remember { mutableStateOf("days") }
        NytheModernDialog("Snooze Alias", "How long should incoming forwards be paused?", NytheIcons.Pause, semantics.paused, "Pause Alias", onConfirm = { showPauseDialog = false; onPauseAlias(durationVal, durationUnit) }, onDismiss = { showPauseDialog = false }) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Duration: $durationVal", style = MaterialTheme.typography.titleSmall, color = scheme.onSurface)
                Slider(durationVal.toFloat(), { durationVal = it.toInt().coerceIn(1, 10) }, valueRange = 1f..10f, steps = 8, modifier = Modifier.width(180.dp))
            }
            NytheSegmentedControl(units.map { it.label }, units.indexOfFirst { it.key == durationUnit }.coerceAtLeast(0), { durationUnit = units[it].key }, compact = true)
        }
    }

    editingField?.let { field ->
        var textVal by remember(field, alias) { mutableStateOf(when (field) { "description" -> alias.description; "from_name" -> alias.fromName; "recipients" -> alias.recipients; else -> "" }) }
        NytheModernDialog(when (field) { "description" -> "Edit Description"; "from_name" -> "Edit Sender Name"; else -> "Edit Recipients" }, icon = NytheIcons.Edit, confirmText = "Save", onConfirm = {
            editingField = null
            onUpdateMetadata(if (field == "description") textVal.trim() else alias.description, if (field == "from_name") textVal.trim() else alias.fromName, if (field == "recipients") textVal.trim() else alias.recipients)
        }, onDismiss = { editingField = null }) {
            if (field == "recipients" && availableRecipients.isNotEmpty()) {
                val active = uniffiParseCsvItems(textVal).toSet()
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    availableRecipients.forEach { rec -> FilterChip(rec in active, { textVal = uniffiToggleCsvItem(textVal, rec, true) }, shape = RoundedCornerShape(10.dp), label = { Text(rec, fontSize = 12.sp) }) }
                }
            }
            NytheInputField(textVal, { textVal = it }, singleLine = field != "description", minLines = if (field == "description") 3 else 1)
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
