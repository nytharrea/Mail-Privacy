package net.mailx.android.ui.screens

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.core.uniffi.AliasRow
import net.mailx.android.core.uniffi.uniffiAliasFilterChips
import net.mailx.android.ui.components.*
import net.mailx.android.ui.model.FilterUiState
import net.mailx.android.ui.model.UiAlias
import net.mailx.android.ui.theme.MailxIcons

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AliasesTab(
    aliases: List<UiAlias>,
    aliasRowsById: Map<String, AliasRow> = emptyMap(),
    isLoading: Boolean,
    isWebSession: Boolean = true,
    filterState: FilterUiState,
    onRefresh: () -> Unit,
    onSearchQueryChange: (String) -> Unit,
    onSelectFilterChip: (String) -> Unit,
    onOpenFilterSheet: () -> Unit,
    onSelectAlias: (UiAlias) -> Unit,
    onCopyOrWildcard: (UiAlias) -> Unit,
    onToggleEnabled: (UiAlias, Boolean) -> Unit,
    onTogglePinned: (UiAlias, Boolean) -> Unit = { _, _ -> },
    onBulkSetEnabled: (List<String>, Boolean) -> Unit = { _, _ -> },
    onBulkSetPinned: (List<String>, Boolean) -> Unit = { _, _ -> },
    onBulkDelete: (List<String>) -> Unit = {},
    onBulkRestore: (List<String>) -> Unit = {},
    onBulkForget: (List<String>) -> Unit = {},
    onOpenCreateSheet: () -> Unit
) {
    var selectionMode by remember { mutableStateOf(false) }
    var selectedIds by remember { mutableStateOf(setOf<String>()) }
    val scheme = MaterialTheme.colorScheme
    val filterChips = remember(isWebSession) { uniffiAliasFilterChips(isWebSession) }

    BackHandler(enabled = selectionMode) { selectionMode = false; selectedIds = emptySet() }
    LaunchedEffect(aliases, filterState.selectedChip) {
        selectedIds = selectedIds.intersect(aliases.map { it.id }.toSet())
        if (aliases.isEmpty()) selectionMode = false
    }

    fun runBulk(action: (List<String>) -> Unit) {
        action(selectedIds.toList())
        selectionMode = false
        selectedIds = emptySet()
    }

    Column(Modifier.fillMaxSize().padding(horizontal = 16.dp)) {
        Spacer(Modifier.height(6.dp))
        OutlinedTextField(
            value = filterState.searchQuery,
            onValueChange = onSearchQueryChange,
            leadingIcon = { Icon(MailxIcons.Search, "Search", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp)) },
            trailingIcon = {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (filterState.searchQuery.isNotEmpty()) {
                        IconButton(onClick = { onSearchQueryChange("") }, modifier = Modifier.size(44.dp)) { Icon(MailxIcons.Close, "Clear search", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp)) }
                    }
                    if (isWebSession) {
                        IconButton(onClick = { selectionMode = !selectionMode; if (!selectionMode) selectedIds = emptySet() }, modifier = Modifier.size(44.dp)) {
                            Icon(MailxIcons.CheckBox, "Bulk Select", tint = if (selectionMode) scheme.primary else scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                        }
                    }
                    IconButton(onClick = onOpenFilterSheet, modifier = Modifier.size(44.dp)) {
                        Icon(MailxIcons.Sliders, "Filter and Sort", tint = if (filterState.isCustomFilterActive) scheme.primary else scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                    }
                }
            },
            placeholder = { Text("Search aliases, domains, notes...", style = MaterialTheme.typography.bodyMedium, color = scheme.onSurfaceVariant) },
            singleLine = true, shape = RoundedCornerShape(14.dp),
            colors = OutlinedTextFieldDefaults.colors(focusedContainerColor = scheme.surfaceContainerLow, unfocusedContainerColor = scheme.surfaceContainerLow, focusedBorderColor = scheme.primary, unfocusedBorderColor = scheme.outlineVariant),
            modifier = Modifier.fillMaxWidth()
        )
        Spacer(Modifier.height(8.dp))

        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            filterChips.forEach { opt ->
                val selected = filterState.selectedChip == opt.key
                FilterChip(
                    selected = selected, onClick = { onSelectFilterChip(opt.key) }, shape = RoundedCornerShape(10.dp),
                    colors = FilterChipDefaults.filterChipColors(selectedContainerColor = scheme.primary, selectedLabelColor = scheme.onPrimary, containerColor = scheme.surfaceContainerLow, labelColor = scheme.onSurfaceVariant),
                    border = FilterChipDefaults.filterChipBorder(enabled = true, selected = selected, borderColor = scheme.outlineVariant, selectedBorderColor = scheme.primary),
                    label = { Text(opt.label, fontSize = 12.sp, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium) }
                )
            }
        }

        AnimatedVisibility(visible = selectionMode && isWebSession) {
            MailxCard(radius = 16.dp, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp), modifier = Modifier.padding(top = 6.dp, bottom = 4.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("${selectedIds.size} selected", style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        TextButton(onClick = { selectedIds = if (selectedIds.size == aliases.size) emptySet() else aliases.map { it.id }.toSet() }, modifier = Modifier.heightIn(min = 48.dp)) {
                            Text(if (selectedIds.size == aliases.size) "Clear" else "Select All", style = MaterialTheme.typography.labelMedium, color = scheme.primary)
                        }
                        IconButton(onClick = { selectionMode = false; selectedIds = emptySet() }, modifier = Modifier.size(48.dp)) {
                            Icon(MailxIcons.Close, "Exit bulk selection", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                        }
                    }
                }
                val hasSel = selectedIds.isNotEmpty()
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    if (filterState.selectedChip != "deleted") {
                        BulkActionChip("Enable", hasSel) { runBulk { onBulkSetEnabled(it, true) } }
                        BulkActionChip("Disable", hasSel) { runBulk { onBulkSetEnabled(it, false) } }
                        BulkActionChip("Pin", hasSel) { runBulk { onBulkSetPinned(it, true) } }
                        BulkActionChip("Unpin", hasSel) { runBulk { onBulkSetPinned(it, false) } }
                        BulkActionChip("Delete", hasSel, destructive = true) { runBulk(onBulkDelete) }
                    } else {
                        BulkActionChip("Restore", hasSel) { runBulk(onBulkRestore) }
                        BulkActionChip("Forget", hasSel, destructive = true) { runBulk(onBulkForget) }
                    }
                }
            }
        }

        PullToRefreshBox(isRefreshing = isLoading, onRefresh = onRefresh, modifier = Modifier.fillMaxSize()) {
            if (isLoading && aliases.isEmpty()) {
                MailxAliasSkeletonList(count = 6, modifier = Modifier.padding(top = 8.dp))
            } else if (aliases.isEmpty()) {
                EmptyStateBox(MailxIcons.AtSign, if (filterState.searchQuery.isNotEmpty()) "No aliases match \"${filterState.searchQuery}\"" else "No aliases in this view", "Create a new alias or switch your active filter chip.", "New Alias", onOpenCreateSheet)
            } else {
                val pinned = remember(aliases) { aliases.filter { it.pinned } }
                val regular = remember(aliases) { aliases.filterNot { it.pinned } }
                LazyColumn(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(10.dp), contentPadding = PaddingValues(top = 6.dp, bottom = 92.dp)) {
                    if (pinned.isNotEmpty()) {
                        item(key = "sec_pinned_hdr") { MailxSectionHeader("Pinned", countBadge = pinned.size) }
                        item(key = "sec_pinned_grp") {
                            AliasGroupCard(pinned, aliasRowsById, selectionMode, selectedIds, isWebSession, onSelectAlias, { selectionMode = true; selectedIds = selectedIds + it }, { selectedIds = if (it in selectedIds) selectedIds - it else selectedIds + it }, onCopyOrWildcard, onToggleEnabled, onTogglePinned)
                        }
                    }
                    if (regular.isNotEmpty()) {
                        item(key = "sec_all_hdr") { MailxSectionHeader(if (filterState.isCustomFilterActive || filterState.searchQuery.isNotEmpty()) "Filtered Aliases" else "All Aliases", countBadge = regular.size) }
                        item(key = "sec_all_grp") {
                            AliasGroupCard(regular, aliasRowsById, selectionMode, selectedIds, isWebSession, onSelectAlias, { selectionMode = true; selectedIds = selectedIds + it }, { selectedIds = if (it in selectedIds) selectedIds - it else selectedIds + it }, onCopyOrWildcard, onToggleEnabled, onTogglePinned)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun AliasGroupCard(
    items: List<UiAlias>,
    aliasRowsById: Map<String, AliasRow>,
    selectionMode: Boolean,
    selectedIds: Set<String>,
    isWebSession: Boolean,
    onSelectAlias: (UiAlias) -> Unit,
    onLongSelect: (String) -> Unit,
    onToggleSelect: (String) -> Unit,
    onCopyOrWildcard: (UiAlias) -> Unit,
    onToggleEnabled: (UiAlias, Boolean) -> Unit,
    onTogglePinned: (UiAlias, Boolean) -> Unit
) {
    MailxSettingsGroupCard {
        items.forEachIndexed { idx, alias ->
            AliasCard(
                alias = alias, aliasRow = aliasRowsById[alias.id], selectionMode = selectionMode, isSelected = alias.id in selectedIds,
                onClick = { onSelectAlias(alias) },
                onLongClick = if (isWebSession) ({ onLongSelect(alias.id) }) else null,
                onToggleSelect = { onToggleSelect(alias.id) },
                onCopyOrWildcard = { onCopyOrWildcard(alias) },
                onToggleEnabled = { onToggleEnabled(alias, it) },
                onTogglePinned = { onTogglePinned(alias, it) }
            )
            if (idx < items.lastIndex) MailxGroupDivider(startIndent = false)
        }
    }
}

@Composable
private fun BulkActionChip(label: String, enabled: Boolean, destructive: Boolean = false, onClick: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    FilledTonalButton(
        enabled = enabled, onClick = onClick, shape = RoundedCornerShape(10.dp),
        colors = ButtonDefaults.filledTonalButtonColors(containerColor = if (destructive) scheme.errorContainer else scheme.surfaceContainerHigh, contentColor = if (destructive) scheme.onErrorContainer else scheme.onSurface),
        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp), modifier = Modifier.heightIn(min = 36.dp)
    ) { Text(label, fontSize = 12.sp, fontWeight = FontWeight.SemiBold) }
}
