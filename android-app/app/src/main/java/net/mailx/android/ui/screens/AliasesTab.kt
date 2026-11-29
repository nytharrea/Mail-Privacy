package net.mailx.android.ui.screens

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.BorderStroke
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
import net.mailx.android.ui.components.AliasCard
import net.mailx.android.ui.components.EmptyStateBox
import net.mailx.android.ui.components.MailxAliasSkeletonList
import net.mailx.android.ui.components.MailxGroupDivider
import net.mailx.android.ui.components.MailxSectionHeader
import net.mailx.android.ui.components.MailxSettingsGroupCard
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

    BackHandler(enabled = selectionMode) {
        selectionMode = false
        selectedIds = emptySet()
    }

    LaunchedEffect(aliases, filterState.selectedChip) {
        val validIds = aliases.map { it.id }.toSet()
        selectedIds = selectedIds.intersect(validIds)
        if (aliases.isEmpty()) selectionMode = false
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp)
    ) {
        Spacer(modifier = Modifier.height(6.dp))

        OutlinedTextField(
            value = filterState.searchQuery,
            onValueChange = onSearchQueryChange,
            leadingIcon = {
                Icon(
                    imageVector = MailxIcons.Search,
                    contentDescription = "Search",
                    tint = scheme.onSurfaceVariant,
                    modifier = Modifier.size(18.dp)
                )
            },
            trailingIcon = {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (filterState.searchQuery.isNotEmpty()) {
                        IconButton(
                            onClick = { onSearchQueryChange("") },
                            modifier = Modifier.size(44.dp)
                        ) {
                            Icon(
                                imageVector = MailxIcons.Close,
                                contentDescription = "Clear search",
                                tint = scheme.onSurfaceVariant,
                                modifier = Modifier.size(18.dp)
                            )
                        }
                    }
                    if (isWebSession) {
                        IconButton(
                            onClick = {
                                selectionMode = !selectionMode
                                if (!selectionMode) selectedIds = emptySet()
                            },
                            modifier = Modifier.size(44.dp)
                        ) {
                            Icon(
                                imageVector = MailxIcons.CheckBox,
                                contentDescription = "Bulk Select",
                                tint = if (selectionMode) scheme.primary else scheme.onSurfaceVariant,
                                modifier = Modifier.size(18.dp)
                            )
                        }
                    }
                    IconButton(
                        onClick = onOpenFilterSheet,
                        modifier = Modifier.size(44.dp)
                    ) {
                        Icon(
                            imageVector = MailxIcons.Sliders,
                            contentDescription = "Filter and Sort",
                            tint = if (filterState.isCustomFilterActive) scheme.primary else scheme.onSurfaceVariant,
                            modifier = Modifier.size(18.dp)
                        )
                    }
                }
            },
            placeholder = {
                Text(
                    text = "Search aliases, domains, notes...",
                    style = MaterialTheme.typography.bodyMedium,
                    color = scheme.onSurfaceVariant
                )
            },
            singleLine = true,
            shape = RoundedCornerShape(14.dp),
            colors = OutlinedTextFieldDefaults.colors(
                focusedContainerColor = scheme.surfaceContainerLow,
                unfocusedContainerColor = scheme.surfaceContainerLow,
                focusedBorderColor = scheme.primary,
                unfocusedBorderColor = scheme.outlineVariant
            ),
            modifier = Modifier.fillMaxWidth()
        )

        Spacer(modifier = Modifier.height(8.dp))

        val filterChips = remember(isWebSession) {
            buildList {
                add("active_inactive" to "All")
                add("pinned_only" to "Pinned")
                add("high_spam" to "High Spam")
                add("active" to "Active")
                add("wildcard_only" to "Wildcard")
                add("catch_all" to "Catch-all")
                add("inactive" to "Disabled")
                if (isWebSession) add("deleted" to "Trash")
            }
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            filterChips.forEach { (key, label) ->
                val isSelected = filterState.selectedChip == key
                FilterChip(
                    selected = isSelected,
                    onClick = { onSelectFilterChip(key) },
                    shape = RoundedCornerShape(10.dp),
                    colors = FilterChipDefaults.filterChipColors(
                        selectedContainerColor = scheme.primary,
                        selectedLabelColor = scheme.onPrimary,
                        containerColor = scheme.surfaceContainerLow,
                        labelColor = scheme.onSurfaceVariant
                    ),
                    border = FilterChipDefaults.filterChipBorder(
                        enabled = true,
                        selected = isSelected,
                        borderColor = scheme.outlineVariant,
                        selectedBorderColor = scheme.primary
                    ),
                    label = {
                        Text(
                            text = label,
                            fontSize = 12.sp,
                            fontWeight = if (isSelected) FontWeight.SemiBold else FontWeight.Medium
                        )
                    }
                )
            }
        }

        AnimatedVisibility(visible = selectionMode && isWebSession) {
            Surface(
                shape = RoundedCornerShape(16.dp),
                color = scheme.surfaceContainer,
                border = BorderStroke(0.75.dp, scheme.outlineVariant),
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 6.dp, bottom = 4.dp)
            ) {
                Column(
                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            text = "${selectedIds.size} selected",
                            style = MaterialTheme.typography.labelLarge,
                            fontWeight = FontWeight.SemiBold,
                            color = scheme.onSurface
                        )
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            TextButton(
                                onClick = {
                                    selectedIds = if (selectedIds.size == aliases.size) {
                                        emptySet()
                                    } else {
                                        aliases.map { it.id }.toSet()
                                    }
                                },
                                modifier = Modifier.heightIn(min = 48.dp)
                            ) {
                                Text(
                                    text = if (selectedIds.size == aliases.size) "Clear" else "Select All",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = scheme.primary
                                )
                            }
                            IconButton(
                                onClick = {
                                    selectionMode = false
                                    selectedIds = emptySet()
                                },
                                modifier = Modifier.size(48.dp)
                            ) {
                                Icon(
                                    imageVector = MailxIcons.Close,
                                    contentDescription = "Exit bulk selection",
                                    tint = scheme.onSurfaceVariant,
                                    modifier = Modifier.size(18.dp)
                                )
                            }
                        }
                    }

                    val idsList = selectedIds.toList()
                    val isDeletedView = filterState.selectedChip == "deleted"
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        if (!isDeletedView) {
                            BulkActionChip("Enable", idsList.isNotEmpty()) {
                                onBulkSetEnabled(idsList, true)
                                selectionMode = false
                                selectedIds = emptySet()
                            }
                            BulkActionChip("Disable", idsList.isNotEmpty()) {
                                onBulkSetEnabled(idsList, false)
                                selectionMode = false
                                selectedIds = emptySet()
                            }
                            BulkActionChip("Pin", idsList.isNotEmpty()) {
                                onBulkSetPinned(idsList, true)
                                selectionMode = false
                                selectedIds = emptySet()
                            }
                            BulkActionChip("Unpin", idsList.isNotEmpty()) {
                                onBulkSetPinned(idsList, false)
                                selectionMode = false
                                selectedIds = emptySet()
                            }
                            BulkActionChip("Delete", idsList.isNotEmpty(), destructive = true) {
                                onBulkDelete(idsList)
                                selectionMode = false
                                selectedIds = emptySet()
                            }
                        } else {
                            BulkActionChip("Restore", idsList.isNotEmpty()) {
                                onBulkRestore(idsList)
                                selectionMode = false
                                selectedIds = emptySet()
                            }
                            BulkActionChip("Forget", idsList.isNotEmpty(), destructive = true) {
                                onBulkForget(idsList)
                                selectionMode = false
                                selectedIds = emptySet()
                            }
                        }
                    }
                }
            }
        }

        PullToRefreshBox(
            isRefreshing = isLoading,
            onRefresh = onRefresh,
            modifier = Modifier.fillMaxSize()
        ) {
            if (isLoading && aliases.isEmpty()) {
                MailxAliasSkeletonList(
                    count = 6,
                    modifier = Modifier.padding(top = 8.dp)
                )
            } else if (aliases.isEmpty()) {
                EmptyStateBox(
                    icon = MailxIcons.AtSign,
                    title = if (filterState.searchQuery.isNotEmpty()) {
                        "No aliases match \"${filterState.searchQuery}\""
                    } else {
                        "No aliases in this view"
                    },
                    subtitle = "Create a new alias or switch your active filter chip.",
                    actionLabel = "New Alias",
                    onActionClick = onOpenCreateSheet
                )
            } else {
                val pinnedAliases = remember(aliases) { aliases.filter { it.pinned } }
                val regularAliases = remember(aliases) { aliases.filterNot { it.pinned } }

                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                    contentPadding = PaddingValues(top = 6.dp, bottom = 92.dp)
                ) {
                    if (pinnedAliases.isNotEmpty()) {
                        item(key = "section_pinned_header") {
                            MailxSectionHeader(
                                title = "Pinned",
                                countBadge = pinnedAliases.size
                            )
                        }
                        item(key = "section_pinned_group") {
                            MailxSettingsGroupCard {
                                pinnedAliases.forEachIndexed { idx, alias ->
                                    val isSelected = selectedIds.contains(alias.id)
                                    AliasCard(
                                        alias = alias,
                                        aliasRow = aliasRowsById[alias.id],
                                        selectionMode = selectionMode,
                                        isSelected = isSelected,
                                        onClick = { onSelectAlias(alias) },
                                        onLongClick = if (isWebSession) {
                                            {
                                                selectionMode = true
                                                selectedIds = selectedIds + alias.id
                                            }
                                        } else null,
                                        onToggleSelect = {
                                            selectedIds = if (isSelected) selectedIds - alias.id else selectedIds + alias.id
                                        },
                                        onCopyOrWildcard = { onCopyOrWildcard(alias) },
                                        onToggleEnabled = { newState -> onToggleEnabled(alias, newState) },
                                        onTogglePinned = { newPin -> onTogglePinned(alias, newPin) }
                                    )
                                    if (idx < pinnedAliases.lastIndex) {
                                        MailxGroupDivider(startIndent = false)
                                    }
                                }
                            }
                        }
                    }

                    if (regularAliases.isNotEmpty()) {
                        item(key = "section_all_header") {
                            MailxSectionHeader(
                                title = if (filterState.isCustomFilterActive || filterState.searchQuery.isNotEmpty()) {
                                    "Filtered Aliases"
                                } else {
                                    "All Aliases"
                                },
                                countBadge = regularAliases.size
                            )
                        }
                        item(key = "section_all_group") {
                            MailxSettingsGroupCard {
                                regularAliases.forEachIndexed { idx, alias ->
                                    val isSelected = selectedIds.contains(alias.id)
                                    AliasCard(
                                        alias = alias,
                                        aliasRow = aliasRowsById[alias.id],
                                        selectionMode = selectionMode,
                                        isSelected = isSelected,
                                        onClick = { onSelectAlias(alias) },
                                        onLongClick = if (isWebSession) {
                                            {
                                                selectionMode = true
                                                selectedIds = selectedIds + alias.id
                                            }
                                        } else null,
                                        onToggleSelect = {
                                            selectedIds = if (isSelected) selectedIds - alias.id else selectedIds + alias.id
                                        },
                                        onCopyOrWildcard = { onCopyOrWildcard(alias) },
                                        onToggleEnabled = { newState -> onToggleEnabled(alias, newState) },
                                        onTogglePinned = { newPin -> onTogglePinned(alias, newPin) }
                                    )
                                    if (idx < regularAliases.lastIndex) {
                                        MailxGroupDivider(startIndent = false)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun BulkActionChip(
    label: String,
    enabled: Boolean,
    destructive: Boolean = false,
    onClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    FilledTonalButton(
        enabled = enabled,
        onClick = onClick,
        shape = RoundedCornerShape(10.dp),
        colors = ButtonDefaults.filledTonalButtonColors(
            containerColor = if (destructive) scheme.errorContainer else scheme.surfaceContainerHigh,
            contentColor = if (destructive) scheme.onErrorContainer else scheme.onSurface
        ),
        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
        modifier = Modifier.heightIn(min = 36.dp)
    ) {
        Text(
            text = label,
            fontSize = 12.sp,
            fontWeight = FontWeight.SemiBold
        )
    }
}
