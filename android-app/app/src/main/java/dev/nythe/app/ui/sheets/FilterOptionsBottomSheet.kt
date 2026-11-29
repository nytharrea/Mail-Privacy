package dev.nythe.app.ui.sheets

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.uniffi.uniffiAliasFilterDialogOptions
import dev.nythe.app.ui.components.NythePrimaryButton
import dev.nythe.app.ui.components.NytheSectionRow
import dev.nythe.app.ui.components.NytheSheetScaffold
import dev.nythe.app.ui.model.AliasSortField
import dev.nythe.app.ui.model.FilterUiState
import dev.nythe.app.ui.model.sortFieldEnum
import dev.nythe.app.ui.theme.NytheIcons

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun FilterOptionsBottomSheet(
    filterState: FilterUiState,
    onApply: (String, AliasSortField, Boolean, Boolean) -> Unit,
    onReset: () -> Unit,
    onDismiss: () -> Unit
) {
    val filterOptions = remember { uniffiAliasFilterDialogOptions() }
    var tempFilter by remember { mutableStateOf(filterState.selectedChip) }
    var tempSort by remember { mutableStateOf(filterState.sortFieldEnum) }
    var tempDesc by remember { mutableStateOf(filterState.sortDescending) }
    var tempPinnedFirst by remember { mutableStateOf(filterState.pinnedFirst) }

    NytheSheetScaffold("Filter & Sort Aliases", onDismiss = onDismiss) {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Status Filter", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onSurface)
                FilledTonalButton(onClick = onReset, shape = RoundedCornerShape(10.dp), contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp), modifier = Modifier.heightIn(min = 36.dp)) {
                    Icon(NytheIcons.FilterOff, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text("Reset", fontSize = 12.sp)
                }
            }
            FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                filterOptions.forEach { opt -> FilterChip(tempFilter == opt.key, { tempFilter = opt.key }, label = { Text(opt.label, fontSize = 12.sp) }) }
            }
            NytheSectionRow("Pin Priority", "Keep pinned aliases at the top regardless of sort order", NytheIcons.Pin, showSwitch = true, switchChecked = tempPinnedFirst, onSwitchChange = { tempPinnedFirst = it })
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Sort Metric", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onSurface)
                FilledTonalButton(onClick = { tempDesc = !tempDesc }, shape = RoundedCornerShape(10.dp), contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp), modifier = Modifier.heightIn(min = 36.dp)) {
                    Icon(if (tempDesc) NytheIcons.ArrowDown else NytheIcons.ArrowUp, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text(if (tempDesc) "Descending" else "Ascending", fontSize = 12.sp)
                }
            }
            FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                AliasSortField.entries.forEach { field -> FilterChip(tempSort == field, { tempSort = field }, label = { Text(field.label, fontSize = 12.sp) }) }
            }
            NythePrimaryButton("Apply Filter & Sort", { onApply(tempFilter, tempSort, tempDesc, tempPinnedFirst) }, Modifier.fillMaxWidth(), height = 48.dp)
        }
    }
}
