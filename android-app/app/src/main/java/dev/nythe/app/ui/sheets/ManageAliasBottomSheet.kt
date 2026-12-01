package dev.nythe.app.ui.sheets

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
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
        if (granted) {
            watchScope.launch { if (onToggleWatched(true)) isWatched = true }
        } else {
            android.widget.Toast.makeText(context, "Enable notification permission in Android settings to watch aliases", android.widget.Toast.LENGTH_LONG).show()
        }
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
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    InspectorMetricCell("${alias.forwards} fwd", semantics.forwarded, Modifier.weight(1f))
                    InspectorMetricCell("${alias.replies} rep", semantics.relay, Modifier.weight(1f))
                    InspectorMetricCell("${alias.sends} sent", scheme.secondary, Modifier.weight(1f))
                    InspectorMetricCell("${alias.blocks} blk", scheme.error, Modifier.weight(1f))
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    NythePrimaryButton(
                        if (alias.wildcard) "Wildcard" else "Copy Alias",
                        { if (alias.wildcard) onOpenWildcardGenerator() else copyToClipboard(context, "Nythe Alias", alias.name) },
                        Modifier.weight(1f),
                        if (alias.wildcard) NytheIcons.Wildcard else NytheIcons.Copy
                    )
                    if (alias.deletedAt.isBlank()) {
                        NytheTonalButton("Send Email", onOpenSendFromAlias, Modifier.weight(1f), NytheIcons.Forward, accentColor = scheme.onSurface)
                    }
                }
            }

            NytheSectionHeader("Routing & Controls")
            val dedupControlRows = remember(schema.controlRows) { schema.controlRows.filterNot { it.actionKey == "toggle_pinned" } }
            NytheSettingsGroupCard {
                dedupControlRows.forEachIndexed { idx, row ->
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
        val unitShort = when (durationUnit) {
            "hours" -> if (durationVal == 1) "hour" else "hours"
            "weeks" -> if (durationVal == 1) "week" else "weeks"
            else -> if (durationVal == 1) "day" else "days"
        }
        val presets = remember { listOf(Triple("1 hour", 1, "hours"), Triple("1 day", 1, "days"), Triple("3 days", 3, "days"), Triple("1 week", 1, "weeks")) }
        NytheModernDialog("Snooze Alias", "Pause incoming forwards temporarily.", NytheIcons.Pause, semantics.paused, "Pause $durationVal $unitShort", onConfirm = { showPauseDialog = false; onPauseAlias(durationVal, durationUnit) }, onDismiss = { showPauseDialog = false }) {
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                presets.forEach { (label, v, u) ->
                    val selected = durationVal == v && durationUnit == u
                    Surface(
                        shape = CircleShape,
                        color = if (selected) scheme.primary.copy(alpha = 0.16f) else scheme.surfaceContainerHigh,
                        border = if (selected) BorderStroke(1.dp, scheme.primary) else null,
                        modifier = Modifier.clip(CircleShape).clickable { durationVal = v; durationUnit = u }
                    ) {
                        Text(label, fontSize = 12.sp, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium, color = if (selected) scheme.primary else scheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 12.dp, vertical = 7.dp))
                    }
                }
            }
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Custom: $durationVal $unitShort", style = MaterialTheme.typography.labelLarge, color = scheme.onSurface)
                Slider(durationVal.toFloat(), { durationVal = it.toInt().coerceIn(1, 10) }, valueRange = 1f..10f, steps = 8, modifier = Modifier.width(170.dp))
            }
            NytheSegmentedControl(units.map { it.label }, units.indexOfFirst { it.key == durationUnit }.coerceAtLeast(0), { durationUnit = units[it].key }, compact = true)
        }
    }

    editingField?.let { field ->
        var textVal by remember(field, alias) { mutableStateOf(when (field) { "description" -> alias.description; "from_name" -> alias.fromName; "recipients" -> alias.recipients; else -> "" }) }
        var customRecipientInput by remember(field, alias) { mutableStateOf("") }
        val activeRecipients = remember(textVal, field) { if (field == "recipients") uniffiParseCsvItems(textVal).toSet() else emptySet() }
        val confirmLabel = when (field) {
            "recipients" -> if (activeRecipients.isNotEmpty()) "Save (${activeRecipients.size})" else "Save"
            else -> "Save"
        }
        NytheModernDialog(
            title = when (field) { "description" -> "Edit Description"; "from_name" -> "Sender Display Name"; else -> "Target Recipients" },
            subtitle = when (field) { "from_name" -> "Leave blank to send as the alias address."; "recipients" -> "Select one or more verified inboxes."; else -> null },
            icon = NytheIcons.Edit,
            confirmText = confirmLabel,
            onConfirm = {
                val mergedRecipients = if (field == "recipients" && customRecipientInput.isNotBlank()) {
                    (uniffiParseCsvItems(textVal) + uniffiParseCsvItems(customRecipientInput)).distinct().joinToString(",")
                } else textVal.trim()
                editingField = null
                onUpdateMetadata(
                    if (field == "description") textVal.trim() else alias.description,
                    if (field == "from_name") textVal.trim() else alias.fromName,
                    if (field == "recipients") mergedRecipients else alias.recipients
                )
            },
            onDismiss = { editingField = null }
        ) {
            if (field == "recipients") {
                if (availableRecipients.isNotEmpty()) {
                    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        availableRecipients.forEach { rec ->
                            val selected = rec in activeRecipients
                            Surface(
                                shape = RoundedCornerShape(12.dp),
                                color = if (selected) scheme.primary.copy(alpha = 0.16f) else scheme.surfaceContainerHigh,
                                border = BorderStroke(1.dp, if (selected) scheme.primary else scheme.outlineVariant.copy(alpha = 0.45f)),
                                modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).clickable { textVal = uniffiToggleCsvItem(textVal, rec, true) }
                            ) {
                                Row(Modifier.padding(horizontal = 12.dp, vertical = 10.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                                    Box(Modifier.size(18.dp).clip(CircleShape).background(if (selected) scheme.primary else scheme.outlineVariant.copy(alpha = 0.45f)), contentAlignment = Alignment.Center) {
                                        if (selected) Icon(NytheIcons.Check, null, tint = scheme.onPrimary, modifier = Modifier.size(11.dp))
                                    }
                                    Text(rec, fontSize = 13.sp, fontFamily = FontFamily.Monospace, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal, color = if (selected) scheme.primary else scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                }
                            }
                        }
                    }
                    NytheInputField(customRecipientInput, { customRecipientInput = it }, placeholder = "+ Add custom email (comma-separated)...", singleLine = true)
                } else {
                    NytheInputField(textVal, { textVal = it }, placeholder = "e.g. you@example.com", singleLine = true)
                }
            } else if (field == "description") {
                NytheInputField(
                    value = textVal,
                    onValueChange = { if (it.length <= 200) textVal = it },
                    placeholder = "e.g. Shopping orders & receipts",
                    singleLine = false,
                    minLines = 3,
                    trailingIcon = if (textVal.isNotEmpty()) ({ IconButton(onClick = { textVal = "" }) { Icon(NytheIcons.Close, "Clear", tint = scheme.onSurfaceVariant, modifier = Modifier.size(16.dp)) } }) else null
                )
                Text("${textVal.length}/200", fontSize = 11.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant, modifier = Modifier.align(Alignment.End))
            } else {
                NytheInputField(
                    value = textVal,
                    onValueChange = { textVal = it },
                    placeholder = "e.g. Shopping Alias",
                    singleLine = true,
                    trailingIcon = if (textVal.isNotEmpty()) ({ IconButton(onClick = { textVal = "" }) { Icon(NytheIcons.Close, "Clear", tint = scheme.onSurfaceVariant, modifier = Modifier.size(16.dp)) } }) else null
                )
            }
        }
    }
}

@Composable
private fun InspectorMetricCell(text: String, dotColor: Color, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    Surface(shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh.copy(alpha = 0.65f), modifier = modifier) {
        Row(Modifier.padding(horizontal = 6.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterHorizontally)) {
            Box(Modifier.size(6.dp).clip(CircleShape).background(dotColor))
            Text(text, fontSize = 11.5.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Medium, color = scheme.onSurface, maxLines = 1)
        }
    }
}
