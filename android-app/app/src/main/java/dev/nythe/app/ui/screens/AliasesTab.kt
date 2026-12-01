package dev.nythe.app.ui.screens

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.uniffi.AliasRow
import dev.nythe.app.core.uniffi.uniffiAliasFilterChipCounts
import dev.nythe.app.core.uniffi.uniffiFilterChipDotTone
import dev.nythe.app.core.uniffi.uniffiPresentAliasesTab
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.FilterUiState
import dev.nythe.app.ui.model.UiAlias
import dev.nythe.app.ui.theme.LocalNytheSemanticColors
import dev.nythe.app.ui.theme.NytheIcons

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AliasesTab(
    aliases: List<UiAlias>,
    allAliases: List<UiAlias> = aliases,
    aliasRowsById: Map<String, AliasRow> = emptyMap(),
    isLoading: Boolean,
    isWebSession: Boolean = true,
    filterState: FilterUiState,
    searchExpanded: Boolean = false,
    onSearchExpandedChange: (Boolean) -> Unit = {},
    listState: LazyListState = rememberLazyListState(),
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
    val semantic = LocalNytheSemanticColors.current
    val focusRequester = remember { FocusRequester() }
    val isSearchOpen = searchExpanded || filterState.searchQuery.isNotEmpty()
    val filterChips = remember(isWebSession, allAliases, filterState.searchQuery) {
        uniffiAliasFilterChipCounts(isWebSession, allAliases, filterState.searchQuery)
    }

    BackHandler(enabled = selectionMode) { selectionMode = false; selectedIds = emptySet() }
    BackHandler(enabled = !selectionMode && isSearchOpen) {
        onSearchQueryChange("")
        onSearchExpandedChange(false)
    }
    LaunchedEffect(searchExpanded) {
        if (searchExpanded) runCatching { focusRequester.requestFocus() }
    }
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
        AnimatedVisibility(
            visible = isSearchOpen,
            enter = expandVertically() + fadeIn(),
            exit = shrinkVertically() + fadeOut()
        ) {
            OutlinedTextField(
                value = filterState.searchQuery,
                onValueChange = onSearchQueryChange,
                leadingIcon = { Icon(NytheIcons.Search, "Search", tint = scheme.primary, modifier = Modifier.size(18.dp)) },
                trailingIcon = {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp), modifier = Modifier.padding(end = 6.dp)) {
                        if (filterState.searchQuery.isNotEmpty()) {
                            Surface(shape = CircleShape, color = scheme.primary.copy(alpha = 0.16f)) {
                                Text(
                                    "${aliases.size}",
                                    fontSize = 11.sp,
                                    fontFamily = FontFamily.Monospace,
                                    fontWeight = FontWeight.SemiBold,
                                    color = scheme.primary,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp)
                                )
                            }
                        }
                        IconButton(
                            onClick = {
                                onSearchQueryChange("")
                                onSearchExpandedChange(false)
                            },
                            modifier = Modifier.size(38.dp)
                        ) {
                            Icon(NytheIcons.Close, "Close search", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                        }
                    }
                },
                placeholder = { Text("Search aliases, domains, notes...", style = MaterialTheme.typography.bodyMedium, color = scheme.onSurfaceVariant) },
                singleLine = true,
                shape = RoundedCornerShape(26.dp),
                colors = OutlinedTextFieldDefaults.colors(
                    focusedContainerColor = scheme.surfaceContainerLow,
                    unfocusedContainerColor = scheme.surfaceContainerLow,
                    focusedBorderColor = scheme.primary,
                    unfocusedBorderColor = scheme.primary.copy(alpha = 0.55f)
                ),
                modifier = Modifier.fillMaxWidth().padding(top = 4.dp, bottom = 8.dp).focusRequester(focusRequester)
            )
        }

        Row(
            Modifier.fillMaxWidth().padding(top = if (isSearchOpen) 0.dp else 4.dp, bottom = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Box(Modifier.weight(1f)) {
                Row(
                    Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(end = 18.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    filterChips.forEach { opt ->
                        val selected = filterState.selectedChip == opt.key
                        val dotTone = remember(opt.key) { uniffiFilterChipDotTone(opt.key) }
                        val dotTint = dotTone?.let { resolveSchemaToneColor(it) }
                        Surface(
                            shape = CircleShape,
                            color = if (selected) scheme.primary.copy(alpha = 0.16f) else scheme.surfaceContainerLow,
                            border = if (selected) BorderStroke(1.dp, scheme.primary) else null,
                            modifier = Modifier.height(36.dp).clip(CircleShape).clickable { onSelectFilterChip(opt.key) }
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 12.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                if (dotTint != null && !selected) {
                                    Box(Modifier.size(6.dp).clip(CircleShape).background(dotTint))
                                }
                                Text(
                                    opt.label,
                                    fontSize = 12.5.sp,
                                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                                    color = if (selected) scheme.primary else scheme.onSurfaceVariant
                                )
                                Text(
                                    opt.count.toString(),
                                    fontSize = 11.sp,
                                    fontFamily = FontFamily.Monospace,
                                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                                    color = if (selected) scheme.primary else scheme.onSurfaceVariant.copy(alpha = 0.72f)
                                )
                            }
                        }
                    }
                }
                Box(
                    Modifier.align(Alignment.CenterEnd).width(20.dp).height(36.dp)
                        .background(Brush.horizontalGradient(listOf(Color.Transparent, scheme.background)))
                )
            }

            if (isWebSession) {
                Box(
                    Modifier.size(40.dp).clip(RoundedCornerShape(13.dp))
                        .background(if (selectionMode) scheme.primary.copy(alpha = 0.16f) else scheme.surfaceContainerLow)
                        .border(1.dp, if (selectionMode) scheme.primary else scheme.outlineVariant.copy(alpha = 0.5f), RoundedCornerShape(13.dp))
                        .clickable { selectionMode = !selectionMode; if (!selectionMode) selectedIds = emptySet() },
                    contentAlignment = Alignment.Center
                ) {
                    Icon(NytheIcons.CheckBox, "Bulk Select", tint = if (selectionMode) scheme.primary else scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                }
            }
            Box(
                Modifier.size(40.dp).clip(RoundedCornerShape(13.dp))
                    .background(if (filterState.isCustomFilterActive) scheme.primary.copy(alpha = 0.16f) else scheme.surfaceContainerLow)
                    .border(1.dp, if (filterState.isCustomFilterActive) scheme.primary else scheme.outlineVariant.copy(alpha = 0.5f), RoundedCornerShape(13.dp))
                    .clickable(onClick = onOpenFilterSheet),
                contentAlignment = Alignment.Center
            ) {
                Icon(NytheIcons.Sliders, "Filter and Sort", tint = if (filterState.isCustomFilterActive) scheme.primary else scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                if (filterState.isCustomFilterActive) {
                    Box(Modifier.align(Alignment.TopEnd).padding(6.dp).size(6.dp).clip(CircleShape).background(scheme.primary))
                }
            }
        }

        AnimatedVisibility(visible = selectionMode && isWebSession) {
            NytheCard(radius = 16.dp, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp), modifier = Modifier.padding(top = 4.dp, bottom = 6.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("${selectedIds.size} selected", style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        TextButton(onClick = { selectedIds = if (selectedIds.size == aliases.size) emptySet() else aliases.map { it.id }.toSet() }, modifier = Modifier.heightIn(min = 44.dp)) {
                            Text(if (selectedIds.size == aliases.size) "Clear" else "Select All", style = MaterialTheme.typography.labelMedium, color = scheme.primary)
                        }
                        IconButton(onClick = { selectionMode = false; selectedIds = emptySet() }, modifier = Modifier.size(44.dp)) {
                            Icon(NytheIcons.Close, "Exit bulk selection", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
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
                NytheAliasSkeletonList(count = 6, modifier = Modifier.padding(top = 8.dp))
            } else if (aliases.isEmpty()) {
                val tabState = remember(filterState.searchQuery, filterState.isCustomFilterActive) {
                    uniffiPresentAliasesTab(emptyList(), filterState.searchQuery, filterState.isCustomFilterActive)
                }
                EmptyStateBox(NytheIcons.AtSign, tabState.emptyTitle, tabState.emptySubtitle, "New Alias", onOpenCreateSheet)
            } else {
                val tabState = remember(aliases, filterState.searchQuery, filterState.isCustomFilterActive) {
                    uniffiPresentAliasesTab(aliases, filterState.searchQuery, filterState.isCustomFilterActive)
                }
                val byId = remember(aliases) { aliases.associateBy { it.id } }
                val pinned = remember(tabState.pinnedIds, byId) { tabState.pinnedIds.mapNotNull { byId[it] } }
                val regular = remember(tabState.regularIds, byId) { tabState.regularIds.mapNotNull { byId[it] } }
                LazyColumn(state = listState, modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(8.dp), contentPadding = PaddingValues(top = 6.dp, bottom = 92.dp)) {
                    if (pinned.isNotEmpty()) {
                        item(key = "sec_pinned_hdr") { NytheSectionHeader("Pinned", countBadge = pinned.size) }
                        items(pinned, key = { "pin_${it.id}" }) { alias ->
                            AliasCard(
                                alias = alias, aliasRow = aliasRowsById[alias.id], selectionMode = selectionMode, isSelected = alias.id in selectedIds,
                                onClick = { onSelectAlias(alias) },
                                onLongClick = if (isWebSession) ({ selectionMode = true; selectedIds = selectedIds + alias.id }) else null,
                                onToggleSelect = { selectedIds = if (alias.id in selectedIds) selectedIds - alias.id else selectedIds + alias.id },
                                onCopyOrWildcard = { onCopyOrWildcard(alias) },
                                onToggleEnabled = { onToggleEnabled(alias, it) },
                                onTogglePinned = { onTogglePinned(alias, it) }
                            )
                        }
                    }
                    if (regular.isNotEmpty()) {
                        item(key = "sec_all_hdr") { NytheSectionHeader(tabState.allSectionTitle, countBadge = regular.size) }
                        items(regular, key = { "reg_${it.id}" }) { alias ->
                            AliasCard(
                                alias = alias, aliasRow = aliasRowsById[alias.id], selectionMode = selectionMode, isSelected = alias.id in selectedIds,
                                onClick = { onSelectAlias(alias) },
                                onLongClick = if (isWebSession) ({ selectionMode = true; selectedIds = selectedIds + alias.id }) else null,
                                onToggleSelect = { selectedIds = if (alias.id in selectedIds) selectedIds - alias.id else selectedIds + alias.id },
                                onCopyOrWildcard = { onCopyOrWildcard(alias) },
                                onToggleEnabled = { onToggleEnabled(alias, it) },
                                onTogglePinned = { onTogglePinned(alias, it) }
                            )
                        }
                    }
                }
            }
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
