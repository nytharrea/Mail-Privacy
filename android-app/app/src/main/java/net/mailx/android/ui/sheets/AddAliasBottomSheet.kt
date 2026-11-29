package net.mailx.android.ui.sheets

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.core.uniffi.AliasCreateDraftRecord
import net.mailx.android.core.uniffi.uniffiAliasFormatCatalog
import net.mailx.android.core.uniffi.uniffiBuildAliasCreateJson
import net.mailx.android.core.uniffi.uniffiRandomSuffix
import net.mailx.android.core.uniffi.uniffiValidateWildcardSuffix
import net.mailx.android.ui.components.*
import net.mailx.android.ui.model.DefaultsUiState
import net.mailx.android.ui.model.UiCustomDomain
import net.mailx.android.ui.model.UiWildcardDomainInfo
import net.mailx.android.ui.model.formatAliasTypeLabel
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.LocalReducedMotion
import net.mailx.android.ui.theme.MailxIcons

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AddAliasBottomSheet(
    defaultsState: DefaultsUiState,
    customDomains: List<UiCustomDomain> = emptyList(),
    wildcardDomainInfo: UiWildcardDomainInfo = UiWildcardDomainInfo(0, 2, emptyList(), false),
    onFetchWildcardDomainInfo: (String) -> Unit = {},
    onDismiss: () -> Unit,
    onCreateAlias: (requestJson: String) -> Unit
) {
    val reducedMotion = LocalReducedMotion.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalMailxSemanticColors.current
    val formats = remember { uniffiAliasFormatCatalog() }

    var selectedDomain by remember { mutableStateOf(defaultsState.defaultDomain.ifEmpty { "mailx.net" }) }
    var selectedFormat by remember { mutableStateOf(defaultsState.defaultFormat.ifEmpty { "words" }) }
    var customLocalPart by remember { mutableStateOf("") }
    var wildcardLocalPart by remember { mutableStateOf(uniffiRandomSuffix(8u)) }
    var wildcardDelimiter by remember { mutableStateOf(".") }
    var description by remember { mutableStateOf("") }
    var fromName by remember { mutableStateOf(defaultsState.defaultFromName) }
    var selectedRecipients by remember {
        mutableStateOf(defaultsState.defaultRecipient.split(",").map { it.trim() }.filter { it.isNotEmpty() }.toSet())
    }
    var isSubmitting by remember { mutableStateOf(false) }

    val matchingCustomDomain = remember(selectedDomain, customDomains) {
        customDomains.find { it.name.equals(selectedDomain, ignoreCase = true) }
    }
    LaunchedEffect(selectedDomain, selectedFormat) {
        if (selectedFormat == "wildcard") {
            onFetchWildcardDomainInfo(matchingCustomDomain?.id?.ifBlank { selectedDomain } ?: selectedDomain)
        }
    }

    val wildcardSuffixValid = remember(wildcardLocalPart) { uniffiValidateWildcardSuffix(wildcardLocalPart) }

    MailxSheetScaffold(
        title = "Create New Alias",
        subtitle = "Select domain, generation format, and forwarding destination",
        onDismiss = onDismiss
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("Domain", style = MaterialTheme.typography.labelLarge, color = scheme.onSurfaceVariant)
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    defaultsState.availableDomains.ifEmpty { listOf("mailx.net") }.forEach { dom ->
                        val selected = selectedDomain.equals(dom, ignoreCase = true)
                        val bg by animateColorAsState(if (selected) semantics.relayContainer else scheme.surfaceContainer, if (reducedMotion) snap() else tween(150), label = "dom_$dom")
                        MailxSelectChip("@$dom", selected, bg, if (selected) semantics.onRelayContainer else scheme.onSurface, if (selected) semantics.relay else scheme.outlineVariant, monospace = true, showCheck = true) { selectedDomain = dom }
                    }
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("Generation Format", style = MaterialTheme.typography.labelLarge, color = scheme.onSurfaceVariant)
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    formats.forEach { opt ->
                        val selected = selectedFormat == opt.key
                        val bg by animateColorAsState(if (selected) scheme.primary else scheme.surfaceContainer, if (reducedMotion) snap() else tween(150), label = "fmt_${opt.key}")
                        MailxSelectChip(opt.label, selected, bg, if (selected) scheme.onPrimary else scheme.onSurface, if (selected) scheme.primary else scheme.outlineVariant) { selectedFormat = opt.key }
                    }
                }
            }

            AnimatedVisibility(visible = selectedFormat in listOf("words", "random", "uuid")) {
                MailxCard(radius = 14.dp, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 12.dp)) {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Icon(MailxIcons.Server, null, tint = scheme.primary, modifier = Modifier.size(18.dp))
                        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text("Server-Generated ${formatAliasTypeLabel(selectedFormat)}", style = MaterialTheme.typography.labelLarge, color = scheme.onSurface)
                            Text("The Mailx server assigns the exact unique address on @$selectedDomain when created.", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                        }
                    }
                }
            }

            AnimatedVisibility(visible = selectedFormat == "custom") {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    OutlinedTextField(
                        value = customLocalPart,
                        onValueChange = { customLocalPart = it.trim() },
                        label = { Text("Custom Local Part (1-64 chars)") },
                        suffix = { Text("@$selectedDomain") },
                        singleLine = true,
                        shape = RoundedCornerShape(14.dp),
                        colors = mailxTextFieldColors(),
                        modifier = Modifier.fillMaxWidth()
                    )
                    if (matchingCustomDomain == null) {
                        Text("Custom local parts require a verified custom domain.", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                }
            }

            AnimatedVisibility(visible = selectedFormat == "wildcard") {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        MailxSegmentedControl(listOf("*.", "*+"), if (wildcardDelimiter == ".") 0 else 1, { wildcardDelimiter = if (it == 0) "." else "+" }, compact = true, modifier = Modifier.width(108.dp))
                        MailxInputField(
                            value = wildcardLocalPart,
                            onValueChange = { wildcardLocalPart = it.filter { ch -> ch.isLetterOrDigit() }.take(12) },
                            label = "Suffix (6-12 chars)",
                            trailingIcon = {
                                IconButton(onClick = { wildcardLocalPart = uniffiRandomSuffix(8u) }, modifier = Modifier.size(48.dp)) {
                                    Icon(MailxIcons.RefreshCw, "Random Suffix", modifier = Modifier.size(18.dp))
                                }
                            },
                            modifier = Modifier.weight(1f)
                        )
                    }
                    Text("Pattern: *${wildcardDelimiter}${wildcardLocalPart}@$selectedDomain (${wildcardDomainInfo.count}/${wildcardDomainInfo.limit} used)", style = MaterialTheme.typography.bodySmall, fontFamily = FontFamily.Monospace, color = if (wildcardDomainInfo.isAtLimit) scheme.error else semantics.relay)
                }
            }

            MailxInputField(description, { description = it }, label = "Description / Service Note (Optional)")
            MailxQuickNotePresetsRow(selectedNote = description, onSelect = { description = it })
            MailxInputField(fromName, { fromName = it }, label = "Sender Display Name (Optional)")

            if (defaultsState.availableRecipients.isNotEmpty()) {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("Forwarding Recipients", style = MaterialTheme.typography.labelLarge, color = scheme.onSurfaceVariant)
                    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        defaultsState.availableRecipients.forEach { rec ->
                            val checked = rec in selectedRecipients
                            MailxSelectChip(rec, checked, if (checked) scheme.primaryContainer else scheme.surfaceContainer, if (checked) scheme.onPrimaryContainer else scheme.onSurface, if (checked) scheme.primary else scheme.outlineVariant, showCheck = true) {
                                val next = selectedRecipients.toMutableSet()
                                if (checked) { if (next.size > 1) next.remove(rec) } else next.add(rec)
                                selectedRecipients = next
                            }
                        }
                    }
                }
            }

            MailxPrimaryButton(
                text = if (isSubmitting) "Creating..." else "Create & Copy",
                icon = MailxIcons.Copy,
                enabled = !isSubmitting && (selectedFormat != "custom" || customLocalPart.isNotBlank()) && (selectedFormat != "wildcard" || wildcardSuffixValid),
                onClick = {
                    val built = uniffiBuildAliasCreateJson(
                        AliasCreateDraftRecord(
                            selectedDomain = selectedDomain,
                            resolvedDomainParam = matchingCustomDomain?.id?.ifBlank { selectedDomain } ?: selectedDomain,
                            format = selectedFormat,
                            customLocalPart = customLocalPart,
                            wildcardDelimiter = wildcardDelimiter,
                            wildcardLocalPart = wildcardLocalPart,
                            description = description,
                            fromName = fromName,
                            recipients = selectedRecipients.toList(),
                            defaultRecipient = defaultsState.defaultRecipient
                        )
                    )
                    if (built.ok) {
                        isSubmitting = true
                        onCreateAlias(built.requestJson)
                    }
                },
                modifier = Modifier.fillMaxWidth(),
                height = 50.dp
            )
        }
    }
}
