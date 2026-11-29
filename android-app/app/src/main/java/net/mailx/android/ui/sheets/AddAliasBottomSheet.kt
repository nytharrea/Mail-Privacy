package net.mailx.android.ui.sheets

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.core.MailxRustBridge
import net.mailx.android.ui.components.MailxPrimaryButton
import net.mailx.android.ui.components.MailxSegmentedControl
import net.mailx.android.ui.components.MailxSheetScaffold
import net.mailx.android.ui.components.mailxTextFieldColors
import net.mailx.android.ui.model.DefaultsUiState
import net.mailx.android.ui.model.UiCustomDomain
import net.mailx.android.ui.model.UiWildcardDomainInfo
import net.mailx.android.ui.model.formatAliasTypeLabel
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.LocalReducedMotion
import net.mailx.android.ui.theme.MailxIcons
import org.json.JSONObject
import kotlin.random.Random

private fun randomAlphanumeric(length: Int = 8): String {
    return runCatching {
        val obj = JSONObject(MailxRustBridge.nativeGenerateRandomSuffix(length))
        if (obj.optBoolean("ok", false)) {
            obj.optString("data").takeIf { it.isNotBlank() }
        } else {
            null
        }
    }.getOrNull() ?: run {
        val chars = "abcdefghijklmnopqrstuvwxyz0123456789"
        buildString(length) {
            repeat(length) { append(chars[Random.nextInt(chars.length)]) }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AddAliasBottomSheet(
    defaultsState: DefaultsUiState,
    customDomains: List<UiCustomDomain> = emptyList(),
    wildcardDomainInfo: UiWildcardDomainInfo = UiWildcardDomainInfo(),
    onFetchWildcardDomainInfo: (String) -> Unit = {},
    onDismiss: () -> Unit,
    onCreateAlias: (requestJson: String) -> Unit
) {
    val reducedMotion = LocalReducedMotion.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalMailxSemanticColors.current

    var selectedDomain by remember { mutableStateOf(defaultsState.defaultDomain.ifEmpty { "mailx.net" }) }
    var selectedFormat by remember { mutableStateOf(defaultsState.defaultFormat.ifEmpty { "words" }) }
    var customLocalPart by remember { mutableStateOf("") }
    var wildcardLocalPart by remember { mutableStateOf(randomAlphanumeric(8)) }
    var wildcardDelimiter by remember { mutableStateOf(".") }
    var description by remember { mutableStateOf("") }
    var fromName by remember { mutableStateOf(defaultsState.defaultFromName) }
    var selectedRecipients by remember {
        mutableStateOf(
            defaultsState.defaultRecipient
                .split(",")
                .map { it.trim() }
                .filter { it.isNotEmpty() }
                .toSet()
        )
    }
    var isSubmitting by remember { mutableStateOf(false) }

    val matchingCustomDomain = remember(selectedDomain, customDomains) {
        customDomains.find { it.name.equals(selectedDomain, ignoreCase = true) }
    }

    LaunchedEffect(selectedDomain, selectedFormat) {
        if (selectedFormat == "wildcard") {
            val domainParam = matchingCustomDomain?.id?.ifBlank { selectedDomain } ?: selectedDomain
            onFetchWildcardDomainInfo(domainParam)
        }
    }

    val formats = listOf(
        "words" to "Words",
        "random" to "Random",
        "uuid" to "UUID",
        "wildcard" to "Wildcard *",
        "custom" to "Custom"
    )

    val wildcardSuffixValid = remember(wildcardLocalPart) {
        val len = wildcardLocalPart.trim().length
        len in 6..12 && wildcardLocalPart.trim().all { it.isLetterOrDigit() }
    }

    val fieldColors = mailxTextFieldColors()

    MailxSheetScaffold(
        title = "Create New Alias",
        subtitle = "Select domain, generation format, and forwarding destination",
        onDismiss = onDismiss
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(
                    text = "Domain",
                    style = MaterialTheme.typography.labelLarge,
                    color = scheme.onSurfaceVariant
                )
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    val domains = defaultsState.availableDomains.ifEmpty { listOf("mailx.net") }
                    domains.forEach { dom ->
                        val isSelected = selectedDomain.equals(dom, ignoreCase = true)
                        val pillBg by animateColorAsState(
                            targetValue = if (isSelected) semantics.relayContainer else scheme.surfaceContainer,
                            animationSpec = if (reducedMotion) snap() else tween(150),
                            label = "dom_bg_$dom"
                        )
                        Surface(
                            onClick = { selectedDomain = dom },
                            shape = RoundedCornerShape(12.dp),
                            color = pillBg,
                            border = BorderStroke(
                                width = 0.75.dp,
                                color = if (isSelected) semantics.relay else scheme.outlineVariant
                            )
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 13.dp, vertical = 9.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                Text(
                                    text = "@$dom",
                                    fontSize = 13.sp,
                                    fontFamily = FontFamily.Monospace,
                                    fontWeight = if (isSelected) FontWeight.SemiBold else FontWeight.Medium,
                                    color = if (isSelected) semantics.onRelayContainer else scheme.onSurface
                                )
                                if (isSelected) {
                                    Icon(
                                        imageVector = MailxIcons.Check,
                                        contentDescription = null,
                                        tint = semantics.onRelayContainer,
                                        modifier = Modifier.size(14.dp)
                                    )
                                }
                            }
                        }
                    }
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(
                    text = "Generation Format",
                    style = MaterialTheme.typography.labelLarge,
                    color = scheme.onSurfaceVariant
                )
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    formats.forEach { (fmtKey, fmtLabel) ->
                        val isSelected = selectedFormat == fmtKey
                        val chipBg by animateColorAsState(
                            targetValue = if (isSelected) scheme.primary else scheme.surfaceContainer,
                            animationSpec = if (reducedMotion) snap() else tween(150),
                            label = "fmt_bg_$fmtKey"
                        )
                        Surface(
                            onClick = { selectedFormat = fmtKey },
                            shape = RoundedCornerShape(12.dp),
                            color = chipBg,
                            border = BorderStroke(
                                width = 0.75.dp,
                                color = if (isSelected) scheme.primary else scheme.outlineVariant
                            )
                        ) {
                            Text(
                                text = fmtLabel,
                                fontSize = 13.sp,
                                fontWeight = if (isSelected) FontWeight.SemiBold else FontWeight.Medium,
                                color = if (isSelected) scheme.onPrimary else scheme.onSurface,
                                modifier = Modifier.padding(horizontal = 14.dp, vertical = 9.dp)
                            )
                        }
                    }
                }
            }

            AnimatedVisibility(visible = selectedFormat in listOf("words", "random", "uuid")) {
                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = scheme.surfaceContainer,
                    border = BorderStroke(0.75.dp, scheme.outlineVariant),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Icon(
                            imageVector = MailxIcons.Server,
                            contentDescription = null,
                            tint = scheme.primary,
                            modifier = Modifier.size(18.dp)
                        )
                        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = "Server-Generated ${formatAliasTypeLabel(selectedFormat)}",
                                style = MaterialTheme.typography.labelLarge,
                                color = scheme.onSurface
                            )
                            Text(
                                text = "The Mailx server assigns the exact unique address on @$selectedDomain when created.",
                                style = MaterialTheme.typography.bodySmall,
                                color = scheme.onSurfaceVariant
                            )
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
                        colors = fieldColors,
                        modifier = Modifier.fillMaxWidth()
                    )
                    if (matchingCustomDomain == null) {
                        Text(
                            text = "Custom local parts require a verified custom domain.",
                            style = MaterialTheme.typography.bodySmall,
                            color = scheme.onSurfaceVariant
                        )
                    }
                }
            }

            AnimatedVisibility(visible = selectedFormat == "wildcard") {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        MailxSegmentedControl(
                            options = listOf("*.", "*+"),
                            selectedIndex = if (wildcardDelimiter == ".") 0 else 1,
                            onSelect = { idx -> wildcardDelimiter = if (idx == 0) "." else "+" },
                            compact = true,
                            modifier = Modifier.width(108.dp)
                        )
                        OutlinedTextField(
                            value = wildcardLocalPart,
                            onValueChange = {
                                wildcardLocalPart = it.filter { ch -> ch.isLetterOrDigit() }.take(12)
                            },
                            label = { Text("Suffix (6-12 chars)") },
                            trailingIcon = {
                                IconButton(
                                    onClick = { wildcardLocalPart = randomAlphanumeric(8) },
                                    modifier = Modifier.size(48.dp)
                                ) {
                                    Icon(
                                        MailxIcons.RefreshCw,
                                        contentDescription = "Random Suffix",
                                        modifier = Modifier.size(18.dp)
                                    )
                                }
                            },
                            singleLine = true,
                            shape = RoundedCornerShape(14.dp),
                            colors = fieldColors,
                            modifier = Modifier.weight(1f)
                        )
                    }
                    Text(
                        text = "Pattern: *${wildcardDelimiter}${wildcardLocalPart}@$selectedDomain (${wildcardDomainInfo.count}/${wildcardDomainInfo.limit} used)",
                        style = MaterialTheme.typography.bodySmall,
                        fontFamily = FontFamily.Monospace,
                        color = if (wildcardDomainInfo.isAtLimit) scheme.error else semantics.relay
                    )
                }
            }

            OutlinedTextField(
                value = description,
                onValueChange = { description = it },
                label = { Text("Description / Service Note (Optional)") },
                singleLine = true,
                shape = RoundedCornerShape(14.dp),
                colors = fieldColors,
                modifier = Modifier.fillMaxWidth()
            )

            OutlinedTextField(
                value = fromName,
                onValueChange = { fromName = it },
                label = { Text("Sender Display Name (Optional)") },
                singleLine = true,
                shape = RoundedCornerShape(14.dp),
                colors = fieldColors,
                modifier = Modifier.fillMaxWidth()
            )

            if (defaultsState.availableRecipients.isNotEmpty()) {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(
                        text = "Forwarding Recipients",
                        style = MaterialTheme.typography.labelLarge,
                        color = scheme.onSurfaceVariant
                    )
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        defaultsState.availableRecipients.forEach { rec ->
                            val isChecked = selectedRecipients.contains(rec)
                            Surface(
                                onClick = {
                                    val next = selectedRecipients.toMutableSet()
                                    if (isChecked) {
                                        if (next.size > 1) next.remove(rec)
                                    } else {
                                        next.add(rec)
                                    }
                                    selectedRecipients = next
                                },
                                shape = RoundedCornerShape(12.dp),
                                color = if (isChecked) scheme.primaryContainer else scheme.surfaceContainer,
                                border = BorderStroke(
                                    width = 0.75.dp,
                                    color = if (isChecked) scheme.primary else scheme.outlineVariant
                                )
                            ) {
                                Row(
                                    modifier = Modifier.padding(horizontal = 13.dp, vertical = 9.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                                ) {
                                    if (isChecked) {
                                        Icon(
                                            imageVector = MailxIcons.Check,
                                            contentDescription = null,
                                            tint = scheme.onPrimaryContainer,
                                            modifier = Modifier.size(14.dp)
                                        )
                                    }
                                    Text(
                                        text = rec,
                                        fontSize = 12.sp,
                                        fontWeight = if (isChecked) FontWeight.SemiBold else FontWeight.Medium,
                                        color = if (isChecked) scheme.onPrimaryContainer else scheme.onSurface
                                    )
                                }
                            }
                        }
                    }
                }
            }

            MailxPrimaryButton(
                text = if (isSubmitting) "Creating..." else "Create & Copy",
                icon = MailxIcons.Copy,
                enabled = !isSubmitting &&
                    (selectedFormat != "custom" || customLocalPart.isNotBlank()) &&
                    (selectedFormat != "wildcard" || wildcardSuffixValid),
                onClick = {
                    isSubmitting = true
                    val recipientsStr = selectedRecipients.joinToString(",")
                        .ifEmpty { defaultsState.defaultRecipient }
                    val resolvedDomainParam = matchingCustomDomain?.id?.ifBlank { selectedDomain } ?: selectedDomain
                    val reqObj = JSONObject().apply {
                        put("description", description.trim())
                        put("enabled", true)
                        put("recipients", recipientsStr)
                        put("from_name", fromName.trim())
                        put("format", selectedFormat)
                        put("domain", resolvedDomainParam)
                        if (selectedFormat == "custom" && customLocalPart.isNotEmpty()) {
                            put("local_part", customLocalPart)
                        }
                        if (selectedFormat == "wildcard") {
                            put("wildcard_delimiter", wildcardDelimiter)
                            val suffix = if (wildcardSuffixValid) wildcardLocalPart.trim() else randomAlphanumeric(8)
                            put("wildcard_local_part", suffix)
                        }
                    }
                    onCreateAlias(reqObj.toString())
                },
                modifier = Modifier.fillMaxWidth(),
                height = 50.dp
            )
        }
    }
}
