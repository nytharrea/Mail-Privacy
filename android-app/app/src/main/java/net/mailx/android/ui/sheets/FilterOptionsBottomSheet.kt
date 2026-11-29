package net.mailx.android.ui.sheets

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.ui.components.MailxPrimaryButton
import net.mailx.android.ui.components.MailxSectionRow
import net.mailx.android.ui.components.MailxSheetScaffold
import net.mailx.android.ui.model.AliasSortField
import net.mailx.android.ui.model.FilterUiState
import net.mailx.android.ui.model.sortFieldEnum
import net.mailx.android.ui.theme.MailxIcons

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun FilterOptionsBottomSheet(
    filterState: FilterUiState,
    onApply: (String, AliasSortField, Boolean, Boolean) -> Unit,
    onReset: () -> Unit,
    onDismiss: () -> Unit
) {
    var tempFilter by remember { mutableStateOf(filterState.selectedChip) }
    var tempSort by remember { mutableStateOf(filterState.sortFieldEnum) }
    var tempDesc by remember { mutableStateOf(filterState.sortDescending) }
    var tempPinnedFirst by remember { mutableStateOf(filterState.pinnedFirst) }

    MailxSheetScaffold(
        title = "Filter & Sort Aliases",
        onDismiss = onDismiss
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    text = "Status Filter",
                    style = MaterialTheme.typography.titleSmall,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface
                )

                FilledTonalButton(
                    onClick = onReset,
                    shape = RoundedCornerShape(10.dp),
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                    modifier = Modifier.heightIn(min = 36.dp)
                ) {
                    Icon(
                        imageVector = MailxIcons.FilterOff,
                        contentDescription = null,
                        modifier = Modifier.size(15.dp)
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text("Reset", fontSize = 12.sp)
                }
            }

            val filterOptions = listOf(
                "active_inactive" to "All",
                "active" to "Active",
                "inactive" to "Disabled",
                "pinned_only" to "Pinned",
                "wildcard_only" to "Wildcard (*)",
                "high_spam" to "High Spam",
                "catch_all" to "Catch-all",
                "deleted" to "Trash"
            )

            FlowRow(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                filterOptions.forEach { (key, label) ->
                    FilterChip(
                        selected = tempFilter == key,
                        onClick = { tempFilter = key },
                        label = { Text(label, fontSize = 12.sp) }
                    )
                }
            }

            MailxSectionRow(
                title = "Pin Priority",
                description = "Keep pinned aliases at the top regardless of sort order",
                startIcon = MailxIcons.Pin,
                showSwitch = true,
                switchChecked = tempPinnedFirst,
                onSwitchChange = { tempPinnedFirst = it }
            )

            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    text = "Sort Metric",
                    style = MaterialTheme.typography.titleSmall,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface
                )

                FilledTonalButton(
                    onClick = { tempDesc = !tempDesc },
                    shape = RoundedCornerShape(10.dp),
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                    modifier = Modifier.heightIn(min = 36.dp)
                ) {
                    Icon(
                        imageVector = if (tempDesc) MailxIcons.ArrowDown else MailxIcons.ArrowUp,
                        contentDescription = null,
                        modifier = Modifier.size(15.dp)
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(if (tempDesc) "Descending" else "Ascending", fontSize = 12.sp)
                }
            }

            FlowRow(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                AliasSortField.entries.forEach { field ->
                    FilterChip(
                        selected = tempSort == field,
                        onClick = { tempSort = field },
                        label = { Text(field.label, fontSize = 12.sp) }
                    )
                }
            }

            MailxPrimaryButton(
                text = "Apply Filter & Sort",
                onClick = { onApply(tempFilter, tempSort, tempDesc, tempPinnedFirst) },
                modifier = Modifier.fillMaxWidth(),
                height = 48.dp
            )
        }
    }
}
