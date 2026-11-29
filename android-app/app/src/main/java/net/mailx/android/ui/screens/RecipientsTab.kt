package net.mailx.android.ui.screens

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.core.uniffi.uniffiDnsSetupCards
import net.mailx.android.core.uniffi.uniffiInspectPgpKey
import net.mailx.android.ui.components.*
import net.mailx.android.ui.model.*
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.MailxIcons

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun RecipientsTab(
    aliases: List<UiAlias>,
    recipients: List<UiRecipient>,
    customDomains: List<UiCustomDomain>,
    dnsConfig: UiDnsConfig,
    dnsCheckResults: Map<String, List<UiDnsCheckResult>>,
    defaultsState: DefaultsUiState,
    isWebSession: Boolean = true,
    onRequestSwitchToWebSession: () -> Unit = {},
    onAddRecipient: (String) -> Unit,
    onSendRecipientOtp: (String) -> Unit,
    onVerifyRecipientOtp: (recipientId: String, otp: String) -> Unit,
    onUpdateRecipientPgp: (recipient: UiRecipient, pgpKey: String, pgpEnabled: Boolean, pgpInline: Boolean) -> Unit,
    onDeleteRecipient: (recipientId: String, fallbackRecipients: String) -> Unit,
    onAddCustomDomain: (domainName: String, onCreated: (UiCustomDomain?) -> Unit) -> Unit,
    onVerifyDomainDns: (domainId: String) -> Unit,
    onUpdateCustomDomain: (
        domain: UiCustomDomain,
        description: String,
        recipient: String,
        fromName: String,
        enabled: Boolean,
        catchAll: Boolean,
        createAlias: Boolean
    ) -> Unit,
    onDeleteCustomDomain: (domainId: String) -> Unit,
    onUpdateDefaultRecipient: (String) -> Unit,
    onUpdateDefaultDomain: (String) -> Unit,
    onUpdateDefaultFormat: (String) -> Unit,
    onSyncDefaults: () -> Unit
) {
    val context = LocalContext.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalMailxSemanticColors.current

    if (!isWebSession) {
        Box(Modifier.fillMaxSize().padding(horizontal = 16.dp, vertical = 20.dp), contentAlignment = Alignment.TopCenter) {
            MailxAccessKeyLockedCard(
                featureTitle = "Recipients & Custom Domains",
                detail = "Upstream Mailx Access Keys only permit alias operations. Sign in with Email & Password or Passkey to manage recipients, OpenPGP keys, and custom domains.",
                onSignOutToSwitch = onRequestSwitchToWebSession
            )
        }
        return
    }

    var selectedSection by remember { mutableIntStateOf(0) }
    var showVerifiedOnly by remember { mutableStateOf(false) }
    var expandedRecipientId by remember { mutableStateOf<String?>(null) }
    var showAddRecipient by remember { mutableStateOf(false) }
    var verifyingRecipient by remember { mutableStateOf<UiRecipient?>(null) }
    var pgpEditingRecipient by remember { mutableStateOf<UiRecipient?>(null) }
    var deletingRecipient by remember { mutableStateOf<UiRecipient?>(null) }
    var showAddDomain by remember { mutableStateOf(false) }
    var inspectingDnsDomain by remember { mutableStateOf<UiCustomDomain?>(null) }
    var editingDomain by remember { mutableStateOf<UiCustomDomain?>(null) }

    val displayedRecipients = remember(recipients, defaultsState.availableRecipients, showVerifiedOnly) {
        val base = recipients.ifEmpty {
            defaultsState.availableRecipients.mapIndexed { idx, email ->
                UiRecipient("fallback_$idx", "", email, true, "", false, false, false)
            }
        }
        if (showVerifiedOnly) base.filter { it.isActive } else base
    }

    val recipientStatsMap = remember(aliases, displayedRecipients, defaultsState.defaultRecipient) {
        val defaultRec = defaultsState.defaultRecipient
        displayedRecipients.associate { rec ->
            var count = 0
            var fwds = 0
            for (alias in aliases) {
                if (alias.recipients.contains(rec.email, ignoreCase = true) ||
                    (alias.recipients.isBlank() && defaultRec.contains(rec.email, ignoreCase = true))
                ) {
                    count++; fwds += alias.forwards
                }
            }
            rec.email to (count to fwds)
        }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        item(key = "recipients_domains_segmented") {
            MailxSegmentedControl(
                options = listOf("Recipients", "Domains"),
                selectedIndex = selectedSection,
                onSelect = { selectedSection = it },
                badges = listOf(displayedRecipients.size, customDomains.size + defaultsState.availableDomains.size)
            )
        }

        if (selectedSection == 0) {
            item(key = "recipients_top_filter_bar") {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf(false to "All", true to "Verified").forEach { (flag, label) ->
                            FilterChip(
                                selected = showVerifiedOnly == flag,
                                onClick = { showVerifiedOnly = flag },
                                shape = RoundedCornerShape(10.dp),
                                colors = FilterChipDefaults.filterChipColors(
                                    selectedContainerColor = scheme.primary,
                                    selectedLabelColor = scheme.onPrimary,
                                    containerColor = scheme.surfaceContainerLow,
                                    labelColor = scheme.onSurfaceVariant
                                ),
                                label = { Text(label, fontSize = 12.sp, fontWeight = if (showVerifiedOnly == flag) FontWeight.SemiBold else FontWeight.Medium) }
                            )
                        }
                    }
                    Button(
                        onClick = { showAddRecipient = true },
                        shape = RoundedCornerShape(12.dp),
                        colors = ButtonDefaults.buttonColors(containerColor = scheme.primary, contentColor = scheme.onPrimary),
                        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
                        modifier = Modifier.heightIn(min = 38.dp)
                    ) {
                        Icon(MailxIcons.Add, null, Modifier.size(16.dp)); Spacer(Modifier.width(5.dp))
                        Text("New Recipient", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                    }
                }
            }

            item(key = "recipients_header") {
                MailxSectionHeader("Recipient Addresses", countBadge = displayedRecipients.size, actionText = "Sync", onActionClick = onSyncDefaults)
            }

            if (displayedRecipients.isEmpty()) {
                item(key = "recipients_empty") {
                    EmptyStateBox(MailxIcons.Inbox, "No recipients found", "Add a recipient email address or sync from the server.", "Add Recipient") { showAddRecipient = true }
                }
            } else {
                items(displayedRecipients, key = { it.id.ifEmpty { it.email } }, contentType = { "recipient_card" }) { rec ->
                    val (aliasCnt, fwdCnt) = recipientStatsMap[rec.email] ?: (0 to 0)
                    val isDefault = defaultsState.defaultRecipient.equals(rec.email, ignoreCase = true)
                    val isExpanded = expandedRecipientId == rec.email
                    val canDelete = !rec.id.startsWith("fallback_") && !rec.id.startsWith("default_")
                    var showMenu by remember { mutableStateOf(false) }

                    val iconColor = when {
                        !rec.isActive -> scheme.error
                        rec.hasPgpKey && rec.pgpEnabled -> semantics.forwarded
                        isDefault -> scheme.primary
                        else -> semantics.relay
                    }

                    MailxCard(
                        radius = 16.dp,
                        containerColor = scheme.surfaceContainerLow,
                        borderColor = if (isExpanded) scheme.primary.copy(alpha = 0.45f) else scheme.outlineVariant,
                        onClick = { expandedRecipientId = if (isExpanded) null else rec.email },
                        spacing = 9.dp
                    ) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                            MailxIconBox(if (rec.hasPgpKey && rec.pgpEnabled) MailxIcons.Lock else MailxIcons.Mail, iconColor, iconColor.copy(alpha = 0.14f), 38.dp)
                            Spacer(Modifier.width(12.dp))
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(rec.email, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text("$aliasCnt aliases • $fwdCnt forwarded", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                            }
                            IconButton(onClick = { copyToClipboard(context, "Recipient Email", rec.email, "Recipient email copied") }, modifier = Modifier.size(36.dp)) {
                                Icon(MailxIcons.Copy, "Copy Email", tint = scheme.onSurfaceVariant, modifier = Modifier.size(16.dp))
                            }
                            Box {
                                IconButton(onClick = { showMenu = true }, modifier = Modifier.size(36.dp)) {
                                    Icon(MailxIcons.More, "More Actions", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                                }
                                DropdownMenu(expanded = showMenu, onDismissRequest = { showMenu = false }, shape = RoundedCornerShape(14.dp), containerColor = scheme.surfaceContainerHigh) {
                                    if (!isDefault && rec.isActive) {
                                        DropdownMenuItem(text = { Text("Set as Default", fontSize = 13.5.sp) }, leadingIcon = { Icon(MailxIcons.Check, null, tint = scheme.primary, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; onUpdateDefaultRecipient(rec.email) })
                                    }
                                    DropdownMenuItem(text = { Text(if (rec.hasPgpKey) "Configure PGP Key" else "Add PGP Key", fontSize = 13.5.sp) }, leadingIcon = { Icon(MailxIcons.Key, null, tint = semantics.forwarded, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; pgpEditingRecipient = rec })
                                    DropdownMenuItem(text = { Text("Copy Address", fontSize = 13.5.sp) }, leadingIcon = { Icon(MailxIcons.Copy, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; copyToClipboard(context, "Recipient Email", rec.email, "Recipient email copied") })
                                    if (!rec.isActive) {
                                        DropdownMenuItem(text = { Text("Enter OTP Code", fontSize = 13.5.sp) }, leadingIcon = { Icon(MailxIcons.ShieldCheck, null, tint = semantics.paused, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; verifyingRecipient = rec })
                                    }
                                    if (canDelete) {
                                        HorizontalDivider(color = scheme.outlineVariant.copy(alpha = 0.5f))
                                        DropdownMenuItem(text = { Text("Delete Recipient", fontSize = 13.5.sp, color = scheme.error) }, leadingIcon = { Icon(MailxIcons.Trash, null, tint = scheme.error, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; deletingRecipient = rec })
                                    }
                                }
                            }
                        }

                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                                StatusPill(if (rec.isActive) "Verified" else "Unverified", if (rec.isActive) semantics.forwarded else scheme.error)
                                if (isDefault) StatusPill("Default", scheme.primary)
                                if (rec.hasPgpKey) {
                                    StatusPill(
                                        if (rec.pgpEnabled) (if (rec.pgpInline) "PGP/Inline" else "PGP/MIME") else "PGP Added",
                                        if (rec.pgpEnabled) semantics.relay else scheme.secondary
                                    )
                                }
                            }
                            Icon(if (isExpanded) MailxIcons.ChevronUp else MailxIcons.ChevronDown, "Expand details", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                        }

                        AnimatedVisibility(visible = isExpanded) {
                            val pgpInfo = remember(rec.pgpKey) { if (rec.hasPgpKey) uniffiInspectPgpKey(rec.pgpKey) else null }
                            Column(Modifier.fillMaxWidth().padding(top = 4.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                HorizontalDivider(thickness = 0.75.dp, color = scheme.outlineVariant.copy(alpha = 0.5f))
                                pgpInfo?.takeIf { it.ok }?.let { info ->
                                    val summary = "${info.primaryAlgorithmName} · ${info.subkeyCount} subkey(s) · CRC24 ${if (info.crc24Verified) "OK" else "FAIL"}"
                                    MailxCard(radius = 10.dp, containerColor = if (info.crc24Verified) semantics.forwardedContainer else scheme.surfaceContainer, contentPadding = PaddingValues(horizontal = 11.dp, vertical = 7.dp)) {
                                        Text("RFC-4880 PGP: $summary", fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = if (info.crc24Verified) semantics.onForwardedContainer else scheme.onSurfaceVariant)
                                    }
                                }
                                if (!rec.isActive) {
                                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Button(onClick = { verifyingRecipient = rec }, modifier = Modifier.weight(1f), shape = RoundedCornerShape(10.dp)) { Text("Verify OTP", fontSize = 12.5.sp) }
                                        FilledTonalButton(onClick = { onSendRecipientOtp(rec.id) }, modifier = Modifier.weight(1f), shape = RoundedCornerShape(10.dp)) { Text("Resend OTP", fontSize = 12.5.sp) }
                                    }
                                }
                                if (rec.hasPgpKey) {
                                    SwitchSettingRow("OpenPGP Encryption", "Encrypt forwarded emails to this recipient", rec.pgpEnabled) { onUpdateRecipientPgp(rec, rec.pgpKey, it, rec.pgpInline) }
                                    if (rec.pgpEnabled) {
                                        SwitchSettingRow("PGP/Inline Mode", "Use inline armor instead of PGP/MIME", rec.pgpInline) { onUpdateRecipientPgp(rec, rec.pgpKey, rec.pgpEnabled, it) }
                                    }
                                }
                                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    FilledTonalButton(onClick = { pgpEditingRecipient = rec }, modifier = Modifier.weight(1f).height(38.dp), shape = RoundedCornerShape(10.dp)) {
                                        Icon(MailxIcons.Key, null, tint = scheme.primary, modifier = Modifier.size(15.dp)); Spacer(Modifier.width(6.dp))
                                        Text(if (rec.hasPgpKey) "Update PGP Key" else "Add PGP Key", fontSize = 12.sp, maxLines = 1)
                                    }
                                    if (!isDefault && rec.isActive) {
                                        FilledTonalButton(onClick = { onUpdateDefaultRecipient(rec.email) }, modifier = Modifier.height(38.dp), shape = RoundedCornerShape(10.dp)) {
                                            Icon(MailxIcons.Check, null, Modifier.size(15.dp)); Spacer(Modifier.width(5.dp)); Text("Make Default", fontSize = 12.sp, maxLines = 1)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            item(key = "custom_domains_header") {
                MailxSectionHeader("Custom Domains", countBadge = customDomains.size, actionText = "New Domain", onActionClick = { showAddDomain = true })
            }
            if (customDomains.isEmpty()) {
                item(key = "custom_domains_empty") {
                    EmptyStateBox(MailxIcons.Globe, "No custom domains yet", "Add your own domain and verify TXT, MX, SPF, and DKIM records to use custom aliases.", "Add Custom Domain") { showAddDomain = true }
                }
            } else {
                items(customDomains, key = { it.id.ifEmpty { it.name } }, contentType = { "domain_card" }) { dom ->
                    MailxCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, spacing = 10.dp) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                                MailxIconBox(MailxIcons.Globe, if (dom.isFullyVerified) semantics.forwarded else semantics.paused)
                                Spacer(Modifier.width(12.dp))
                                Column {
                                    Text(dom.name, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                                    if (dom.description.isNotBlank()) Text(dom.description, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                                }
                            }
                            Switch(checked = dom.enabled, onCheckedChange = { onUpdateCustomDomain(dom, dom.description, dom.recipient, dom.fromName, it, dom.catchAll, dom.createAlias) }, colors = mailxSwitchColors())
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            StatusPill(if (dom.isOwnerVerified) "TXT ✓" else "TXT Pending", if (dom.isOwnerVerified) semantics.forwarded else semantics.paused)
                            StatusPill(if (dom.isMxVerified) "MX ✓" else "MX Pending", if (dom.isMxVerified) semantics.forwarded else semantics.paused)
                            StatusPill(if (dom.isSendVerified) "SPF/DKIM ✓" else "SPF/DKIM Pending", if (dom.isSendVerified) semantics.forwarded else semantics.paused)
                        }
                        SwitchSettingRow("Catch-All Routing", "Accept incoming emails sent to any address on this domain", dom.catchAll) {
                            onUpdateCustomDomain(dom, dom.description, dom.recipient, dom.fromName, dom.enabled, it, dom.createAlias)
                        }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            FilledTonalButton(onClick = { inspectingDnsDomain = dom }, modifier = Modifier.weight(1f).heightIn(min = 40.dp), shape = RoundedCornerShape(10.dp)) {
                                Icon(MailxIcons.Server, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text("DNS & Verify", fontSize = 12.sp)
                            }
                            FilledTonalIconButton(onClick = { editingDomain = dom }, shape = RoundedCornerShape(10.dp), modifier = Modifier.size(40.dp)) {
                                Icon(MailxIcons.Edit, "Edit", Modifier.size(16.dp))
                            }
                            FilledTonalIconButton(onClick = { onDeleteCustomDomain(dom.id) }, shape = RoundedCornerShape(10.dp), colors = IconButtonDefaults.filledTonalIconButtonColors(containerColor = scheme.errorContainer, contentColor = scheme.onErrorContainer), modifier = Modifier.size(40.dp)) {
                                Icon(MailxIcons.Trash, "Delete", Modifier.size(16.dp))
                            }
                        }
                    }
                }
            }

            item(key = "shared_domains_header") {
                MailxSectionHeader("Available Domains & Default Selection", countBadge = defaultsState.availableDomains.size, modifier = Modifier.padding(top = 6.dp))
            }
            if (defaultsState.availableDomains.isNotEmpty()) {
                item(key = "shared_domains_group") {
                    MailxSettingsGroupCard {
                        defaultsState.availableDomains.forEachIndexed { idx, domain ->
                            val isSelected = defaultsState.defaultDomain == domain
                            val cnt = remember(aliases, domain) { aliases.count { it.domainPart.equals(domain, ignoreCase = true) } }
                            if (idx > 0) MailxGroupDivider()
                            MailxSectionRow(
                                title = "@$domain",
                                description = if (isSelected) "Active default domain · $cnt aliases" else "$cnt aliases · Tap to set as default",
                                startIcon = MailxIcons.Globe,
                                iconTint = if (isSelected) scheme.primary else semantics.relay,
                                trailingBadge = if (isSelected) "Default" else null,
                                endIcon = if (isSelected) MailxIcons.Check else null,
                                accentColor = if (isSelected) scheme.primary else null,
                                grouped = true,
                                onClick = { onUpdateDefaultDomain(domain) }
                            )
                        }
                    }
                }
            }
        }

        item(key = "recipients_footer_info") {
            Column(Modifier.fillMaxWidth().padding(top = 6.dp)) {
                HorizontalDivider(thickness = 0.75.dp, color = scheme.outlineVariant.copy(alpha = 0.5f))
                Row(Modifier.fillMaxWidth().padding(vertical = 12.dp).alpha(0.85f), verticalAlignment = Alignment.CenterVertically) {
                    Icon(MailxIcons.Info, "Info", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(12.dp))
                    Text("${displayedRecipients.size} recipients, ${customDomains.size} custom domains, ${defaultsState.availableDomains.size} available domains.", fontSize = 12.5.sp, color = scheme.onSurfaceVariant)
                }
            }
        }
    }

    if (showAddRecipient) {
        var newEmail by remember { mutableStateOf("") }
        MailxModernDialog("New Recipient", "Enter the email address where your aliases should forward. A 6-digit OTP will be sent.", icon = MailxIcons.Mail, confirmText = "Add Recipient", confirmEnabled = "@" in newEmail, onConfirm = { val t = newEmail.trim(); showAddRecipient = false; onAddRecipient(t) }, onDismiss = { showAddRecipient = false }) {
            MailxInputField(newEmail, { newEmail = it }, label = "Recipient Email Address", placeholder = "example@proton.me")
        }
    }

    verifyingRecipient?.let { rec ->
        var otpCode by remember { mutableStateOf("") }
        MailxModernDialog("Verify Recipient", "Enter the 6-digit OTP code sent to ${rec.email}:", icon = MailxIcons.ShieldCheck, confirmText = "Verify", confirmEnabled = otpCode.trim().length == 6, onConfirm = { val c = otpCode.trim(); verifyingRecipient = null; onVerifyRecipientOtp(rec.id, c) }, onDismiss = { verifyingRecipient = null }) {
            MailxInputField(otpCode, { otpCode = it.take(6) }, label = "6-Digit OTP Code")
        }
    }

    pgpEditingRecipient?.let { rec ->
        var pgpText by remember(rec) { mutableStateOf(rec.pgpKey) }
        val inspect = remember(pgpText) { if (pgpText.isNotBlank()) uniffiInspectPgpKey(pgpText) else null }
        MailxModernDialog(
            title = "OpenPGP Public Key",
            subtitle = "Paste your ASCII-armored PGP public key for ${rec.email}:",
            icon = MailxIcons.Key,
            iconTint = semantics.forwarded,
            confirmText = "Save Key",
            onConfirm = { val clean = pgpText.trim(); pgpEditingRecipient = null; onUpdateRecipientPgp(rec, clean, clean.isNotEmpty(), rec.pgpInline) },
            onDismiss = { pgpEditingRecipient = null },
            extraDismissAction = if (rec.hasPgpKey) { { TextButton(onClick = { pgpEditingRecipient = null; onUpdateRecipientPgp(rec, "", false, false) }) { Text("Remove", color = scheme.error, fontSize = 13.sp) } } } else null
        ) {
            MailxInputField(pgpText, { pgpText = it }, placeholder = "-----BEGIN PGP PUBLIC KEY BLOCK-----", singleLine = false, minLines = 5, maxLines = 9)
            inspect?.let { info ->
                val (bg, fg) = when {
                    info.ok && info.crc24Verified -> semantics.forwardedContainer to semantics.onForwardedContainer
                    info.validArmor -> semantics.pausedContainer to semantics.onPausedContainer
                    else -> scheme.errorContainer to scheme.onErrorContainer
                }
                MailxCard(radius = 11.dp, containerColor = bg, contentPadding = PaddingValues(10.dp), spacing = 2.dp) {
                    Text(if (info.ok) "Rust RFC-4880 Inspector: Valid OpenPGP Key" else (info.error ?: "Invalid OpenPGP Armor"), fontSize = 12.sp, fontWeight = FontWeight.Bold, color = fg)
                    val detail = if (info.ok) "${info.primaryAlgorithmName} · ${info.subkeyCount} subkeys · ${info.packetCount} packets" else info.keyTypeHint
                    if (detail.isNotBlank()) Text(detail, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = fg)
                }
            }
        }
    }

    deletingRecipient?.let { rec ->
        val others = displayedRecipients.filter { it.email != rec.email && it.isActive }.map { it.email }
        var fallbackEmail by remember { mutableStateOf(others.firstOrNull().orEmpty()) }
        MailxModernDialog("Delete Recipient", "Delete recipient ${rec.email}?", icon = MailxIcons.Trash, iconTint = scheme.error, confirmText = "Delete", isDestructive = true, onConfirm = { val id = rec.id; deletingRecipient = null; onDeleteRecipient(id, fallbackEmail) }, onDismiss = { deletingRecipient = null }) {
            if (others.isNotEmpty()) {
                Text("Fallback recipient for aliases using this address:", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                MailxInputField(fallbackEmail, { fallbackEmail = it }, label = "Fallback Recipient Email")
            }
        }
    }

    if (showAddDomain) {
        var domainInput by remember { mutableStateOf("") }
        MailxModernDialog("Add Custom Domain", "Enter your domain name and configure DNS ownership verification.", icon = MailxIcons.Globe, confirmText = "Add & Configure DNS", confirmEnabled = "." in domainInput, onConfirm = {
            val target = domainInput.trim(); showAddDomain = false
            onAddCustomDomain(target) { created -> if (created != null) inspectingDnsDomain = created }
        }, onDismiss = { showAddDomain = false }) {
            MailxInputField(domainInput, { domainInput = it }, label = "Domain Name", placeholder = "example.net")
            if (dnsConfig.verify.isNotBlank()) {
                MailxCard(radius = 12.dp, containerColor = scheme.surfaceContainerLow, onClick = { copyToClipboard(context, "TXT Record", dnsConfig.verify, "TXT verification value copied") }, contentPadding = PaddingValues(12.dp), spacing = 3.dp) {
                    Text("Type: TXT · Host: @", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                    Text(dnsConfig.verify, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.primary)
                    Text("Tap to copy record", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                }
            }
        }
    }

    inspectingDnsDomain?.let { dom ->
        val checks = dnsCheckResults[dom.id].orEmpty()
        val dnsSetup = remember(dom.name, dnsConfig) { uniffiDnsSetupCards(dom.name, dnsConfig) }
        MailxModernDialog("DNS Records: ${dom.name}", "Add these Rust-generated DNS records at your registrar (tap to copy):", icon = MailxIcons.Server, confirmText = "Verify DNS", onConfirm = { onVerifyDomainDns(dom.id) }, dismissText = "Close", onDismiss = { inspectingDnsDomain = null }) {
            Column(Modifier.fillMaxWidth().heightIn(max = 320.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                dnsSetup.records.forEach { rec ->
                    val title = buildString {
                        append(rec.recordType)
                        if (rec.priorityLabel.isNotBlank()) append(" (${rec.priorityLabel})")
                        append(" · Host: ${rec.host}")
                    }
                    MailxCard(radius = 11.dp, containerColor = scheme.surfaceContainerLow, onClick = { copyToClipboard(context, rec.recordType, rec.value) }, contentPadding = PaddingValues(10.dp), spacing = 2.dp) {
                        Text(title, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Text(rec.value, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.primary)
                        Text(rec.purpose, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                    }
                }
                if (checks.isNotEmpty()) {
                    HorizontalDivider(color = scheme.outlineVariant.copy(alpha = 0.5f))
                    Text("Verification Status:", fontWeight = FontWeight.SemiBold, fontSize = 12.5.sp)
                    checks.forEach { chk ->
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Icon(if (chk.passed) MailxIcons.CheckCircle else MailxIcons.Alert, null, tint = if (chk.passed) semantics.forwarded else scheme.error, modifier = Modifier.size(15.dp))
                            Text(if (chk.passed) "${chk.name}: Verified" else "${chk.name}: ${chk.error}", fontSize = 12.sp)
                        }
                    }
                }
            }
        }
    }

    editingDomain?.let { dom ->
        var desc by remember(dom) { mutableStateOf(dom.description) }
        var fromName by remember(dom) { mutableStateOf(dom.fromName) }
        var rec by remember(dom) { mutableStateOf(dom.recipient) }
        var createAliasAuto by remember(dom) { mutableStateOf(dom.createAlias) }
        MailxModernDialog("${dom.name} Settings", "Configure routing metadata and catch-all behavior.", icon = MailxIcons.Globe, confirmText = "Save", onConfirm = {
            editingDomain = null; onUpdateCustomDomain(dom, desc, rec, fromName, dom.enabled, dom.catchAll, createAliasAuto)
        }, onDismiss = { editingDomain = null }) {
            MailxInputField(desc, { desc = it }, label = "Description")
            MailxInputField(fromName, { fromName = it }, label = "From Name")
            MailxInputField(rec, { rec = it }, label = "Default Recipient Email")
            SwitchSettingRow("Auto-Create Alias on Catch-All", null, createAliasAuto) { createAliasAuto = it }
        }
    }
}

@Composable
private fun StatusPill(text: String, color: Color) = MailxPillBadge(text, color.copy(alpha = 0.14f), color)

@Composable
private fun SwitchSettingRow(title: String, subtitle: String?, checked: Boolean, onCheckedChange: (Boolean) -> Unit) {
    val scheme = MaterialTheme.colorScheme
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
        Column(Modifier.weight(1f)) {
            Text(title, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
            if (!subtitle.isNullOrBlank()) Text(subtitle, fontSize = 12.sp, color = scheme.onSurfaceVariant)
        }
        Switch(checked = checked, onCheckedChange = onCheckedChange, colors = mailxSwitchColors())
    }
}
