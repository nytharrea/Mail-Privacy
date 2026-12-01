package dev.nythe.app.ui.screens

import android.content.ClipboardManager
import android.content.Context
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.uniffi.*
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.*
import dev.nythe.app.ui.theme.LocalNytheSemanticColors
import dev.nythe.app.ui.theme.NytheIcons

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
    onUpdateCustomDomain: (UiCustomDomain, String, String, String, Boolean, Boolean, Boolean) -> Unit,
    onDeleteCustomDomain: (domainId: String) -> Unit,
    onUpdateDefaultRecipient: (String) -> Unit,
    onUpdateDefaultDomain: (String) -> Unit,
    onSyncDefaults: () -> Unit
) {
    val context = LocalContext.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalNytheSemanticColors.current

    if (!isWebSession) {
        Box(Modifier.fillMaxSize().padding(horizontal = 16.dp, vertical = 20.dp), contentAlignment = Alignment.TopCenter) {
            NytheAccessKeyLockedCard(
                "Recipients & Custom Domains",
                "Access Keys only permit alias operations. Sign in with Email & Password or Passkey to manage recipients, OpenPGP keys, and custom domains.",
                onRequestSwitchToWebSession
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
    var deletingCard by remember { mutableStateOf<RecipientCardRecord?>(null) }
    var showAddDomain by remember { mutableStateOf(false) }
    var inspectingDnsDomain by remember { mutableStateOf<UiCustomDomain?>(null) }
    var editingDomain by remember { mutableStateOf<UiCustomDomain?>(null) }
    var deletingDomain by remember { mutableStateOf<UiCustomDomain?>(null) }

    val screen = remember(aliases, recipients, defaultsState, customDomains.size, showVerifiedOnly) {
        uniffiPresentRecipientsScreen(
            aliases, recipients, defaultsState.availableRecipients, defaultsState.defaultRecipient,
            defaultsState.availableDomains, defaultsState.defaultDomain, customDomains.size.toUInt(), showVerifiedOnly
        )
    }
    val domainCardsById = remember(customDomains) {
        uniffiPresentCustomDomainCards(customDomains).associateBy { it.id }
    }

    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 36.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item(key = "recipients_domains_segmented") {
            NytheSegmentedControl(listOf("Recipients", "Domains"), selectedSection, { selectedSection = it }, badges = listOf(screen.items.size, customDomains.size + defaultsState.availableDomains.size))
        }

        if (selectedSection == 0) {
            item(key = "recipients_top_filter_bar") {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf(false to "All", true to "Verified").forEach { (flag, label) ->
                            FilterChip(
                                selected = showVerifiedOnly == flag, onClick = { showVerifiedOnly = flag }, shape = RoundedCornerShape(10.dp),
                                colors = FilterChipDefaults.filterChipColors(selectedContainerColor = scheme.primary, selectedLabelColor = scheme.onPrimary, containerColor = scheme.surfaceContainerLow, labelColor = scheme.onSurfaceVariant),
                                label = { Text(label, fontSize = 12.sp, fontWeight = if (showVerifiedOnly == flag) FontWeight.SemiBold else FontWeight.Medium) }
                            )
                        }
                    }
                    Button(onClick = { showAddRecipient = true }, shape = RoundedCornerShape(12.dp), colors = ButtonDefaults.buttonColors(scheme.primary, scheme.onPrimary), contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp), modifier = Modifier.heightIn(min = 38.dp)) {
                        Icon(NytheIcons.Add, null, Modifier.size(16.dp)); Spacer(Modifier.width(5.dp)); Text("New Recipient", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                    }
                }
            }
            item(key = "recipients_header") { NytheSectionHeader("Recipient Addresses", countBadge = screen.items.size, actionText = "Sync", onActionClick = onSyncDefaults) }

            if (screen.items.isEmpty()) {
                item(key = "recipients_empty") { EmptyStateBox(NytheIcons.Inbox, "No recipients found", "Add a recipient email address or sync from the server.", "Add Recipient") { showAddRecipient = true } }
            } else {
                items(screen.items, key = { it.recipient.id.ifEmpty { it.recipient.email } }, contentType = { "recipient_card" }) { card ->
                    val rec = card.recipient
                    val isExpanded = expandedRecipientId == rec.email
                    var showMenu by remember { mutableStateOf(false) }
                    val iconColor = resolveSchemaToneColor(card.iconTone)

                    NytheCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, borderColor = if (isExpanded) scheme.primary.copy(alpha = 0.45f) else scheme.outlineVariant, onClick = { expandedRecipientId = if (isExpanded) null else rec.email }, spacing = 9.dp) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                            NytheIconBox(if (rec.hasPgpKey && rec.pgpEnabled) NytheIcons.Lock else NytheIcons.Mail, iconColor, iconColor.copy(alpha = 0.14f), 38.dp)
                            Spacer(Modifier.width(12.dp))
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(rec.email, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text(card.statsLine, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                            }
                            IconButton(onClick = { copyToClipboard(context, "Recipient Email", rec.email, "Recipient email copied") }, modifier = Modifier.size(36.dp)) {
                                Icon(NytheIcons.Copy, "Copy Email", tint = scheme.onSurfaceVariant, modifier = Modifier.size(16.dp))
                            }
                            Box {
                                IconButton(onClick = { showMenu = true }, modifier = Modifier.size(36.dp)) { Icon(NytheIcons.More, "More Actions", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp)) }
                                DropdownMenu(showMenu, { showMenu = false }, shape = RoundedCornerShape(14.dp), containerColor = scheme.surfaceContainerHigh) {
                                    if (!card.isDefault && rec.isActive) DropdownMenuItem({ Text("Set as Default", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.Check, null, tint = scheme.primary, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; onUpdateDefaultRecipient(rec.email) })
                                    DropdownMenuItem({ Text(if (rec.hasPgpKey) "Configure PGP Key" else "Add PGP Key", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.Key, null, tint = semantics.forwarded, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; pgpEditingRecipient = rec })
                                    DropdownMenuItem({ Text("Copy Address", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.Copy, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; copyToClipboard(context, "Recipient Email", rec.email, "Recipient email copied") })
                                    if (!rec.isActive) DropdownMenuItem({ Text("Enter OTP Code", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.ShieldCheck, null, tint = semantics.paused, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; verifyingRecipient = rec })
                                    if (card.canDelete) {
                                        HorizontalDivider(color = scheme.outlineVariant.copy(alpha = 0.5f))
                                        DropdownMenuItem({ Text("Delete Recipient", fontSize = 13.5.sp, color = scheme.error) }, leadingIcon = { Icon(NytheIcons.Trash, null, tint = scheme.error, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; deletingCard = card })
                                    }
                                }
                            }
                        }

                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                                StatusPill(if (rec.isActive) "Verified" else "Unverified", if (rec.isActive) semantics.forwarded else scheme.error)
                                if (card.isDefault) StatusPill("Default", scheme.primary)
                                val badge = card.pgpBadge
                                if (badge != null) {
                                    StatusPill(badge, resolveSchemaToneColor(card.pgpBadgeTone))
                                } else {
                                    Surface(
                                        shape = RoundedCornerShape(8.dp),
                                        color = scheme.primary.copy(alpha = 0.14f),
                                        border = BorderStroke(0.75.dp, scheme.primary.copy(alpha = 0.6f)),
                                        modifier = Modifier.clip(RoundedCornerShape(8.dp)).clickable { pgpEditingRecipient = rec }
                                    ) {
                                        Text("+ PGP Key", fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.primary, modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp))
                                    }
                                }
                            }
                            if (!rec.isActive || rec.hasPgpKey) {
                                Icon(if (isExpanded) NytheIcons.ChevronUp else NytheIcons.ChevronDown, "Expand details", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                            }
                        }

                        AnimatedVisibility(visible = isExpanded) {
                            val pgpBanner = remember(rec.pgpKey) { if (rec.hasPgpKey) uniffiPresentPgpSummary(uniffiInspectPgpKey(rec.pgpKey)) else null }
                            Column(Modifier.fillMaxWidth().padding(top = 4.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                HorizontalDivider(thickness = 0.75.dp, color = scheme.outlineVariant.copy(alpha = 0.5f))
                                pgpBanner?.takeIf { it.compactLine.isNotEmpty() }?.let { b ->
                                    val (bg, fg) = resolveSchemaToneContainerPair(if (b.tone == "forwarded") "forwarded" else "muted")
                                    NytheCard(radius = 10.dp, containerColor = bg, contentPadding = PaddingValues(horizontal = 11.dp, vertical = 7.dp)) {
                                        Text(b.compactLine, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = fg)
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
                                    if (rec.pgpEnabled) SwitchSettingRow("PGP/Inline Mode", "Use inline armor instead of PGP/MIME", rec.pgpInline) { onUpdateRecipientPgp(rec, rec.pgpKey, rec.pgpEnabled, it) }
                                }
                                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    FilledTonalButton(onClick = { pgpEditingRecipient = rec }, modifier = Modifier.weight(1f).height(38.dp), shape = RoundedCornerShape(10.dp)) {
                                        Icon(NytheIcons.Key, null, tint = scheme.primary, modifier = Modifier.size(15.dp)); Spacer(Modifier.width(6.dp))
                                        Text(if (rec.hasPgpKey) "Update PGP Key" else "Add PGP Key", fontSize = 12.sp, maxLines = 1)
                                    }
                                    if (!card.isDefault && rec.isActive) {
                                        FilledTonalButton(onClick = { onUpdateDefaultRecipient(rec.email) }, modifier = Modifier.height(38.dp), shape = RoundedCornerShape(10.dp)) {
                                            Icon(NytheIcons.Check, null, Modifier.size(15.dp)); Spacer(Modifier.width(5.dp)); Text("Make Default", fontSize = 12.sp, maxLines = 1)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            item(key = "custom_domains_header") { NytheSectionHeader("Custom Domains", countBadge = customDomains.size, actionText = if (customDomains.isNotEmpty()) "New Domain" else null) { showAddDomain = true } }
            if (customDomains.isEmpty()) {
                item(key = "custom_domains_empty") { EmptyStateBox(NytheIcons.Globe, "No custom domains yet", "Add your own domain and verify TXT, MX, SPF, and DKIM records to use custom aliases.", "Add Custom Domain") { showAddDomain = true } }
            } else {
                items(customDomains, key = { it.id.ifEmpty { it.name } }, contentType = { "domain_card" }) { dom ->
                    val domSchema = domainCardsById[dom.id]
                    NytheCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, spacing = 10.dp) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                                NytheIconBox(NytheIcons.Globe, resolveSchemaToneColor(domSchema?.iconTone ?: "paused"))
                                Spacer(Modifier.width(12.dp))
                                Column {
                                    Text(dom.name, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                                    if (dom.description.isNotBlank()) Text(dom.description, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                                }
                            }
                            Switch(dom.enabled, { onUpdateCustomDomain(dom, dom.description, dom.recipient, dom.fromName, it, dom.catchAll, dom.createAlias) }, colors = nytheSwitchColors())
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            domSchema?.dnsPills.orEmpty().forEach { pill -> StatusPill(pill.label, resolveSchemaToneColor(pill.tone)) }
                        }
                        SwitchSettingRow("Catch-All Routing", "Accept incoming emails sent to any address on this domain", dom.catchAll) { onUpdateCustomDomain(dom, dom.description, dom.recipient, dom.fromName, dom.enabled, it, dom.createAlias) }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            FilledTonalButton(onClick = { inspectingDnsDomain = dom }, modifier = Modifier.weight(1f).heightIn(min = 40.dp), shape = RoundedCornerShape(10.dp)) {
                                Icon(NytheIcons.Server, null, Modifier.size(15.dp)); Spacer(Modifier.width(6.dp)); Text("DNS & Verify", fontSize = 12.sp)
                            }
                            FilledTonalIconButton(onClick = { editingDomain = dom }, shape = RoundedCornerShape(10.dp), modifier = Modifier.size(40.dp)) { Icon(NytheIcons.Edit, "Edit", Modifier.size(16.dp)) }
                            FilledTonalIconButton(onClick = { deletingDomain = dom }, shape = RoundedCornerShape(10.dp), colors = IconButtonDefaults.filledTonalIconButtonColors(scheme.errorContainer, scheme.onErrorContainer), modifier = Modifier.size(40.dp)) { Icon(NytheIcons.Trash, "Delete", Modifier.size(16.dp)) }
                        }
                    }
                }
            }
            item(key = "shared_domains_header") { NytheSectionHeader("Available Domains & Default Selection", countBadge = screen.sharedDomains.size, modifier = Modifier.padding(top = 6.dp)) }
            if (screen.sharedDomains.isNotEmpty()) {
                item(key = "shared_domains_group") {
                    NytheSettingsGroupCard {
                        screen.sharedDomains.forEachIndexed { idx, row ->
                            if (idx > 0) NytheGroupDivider()
                            NytheSectionRow(row.title, row.description, NytheIcons.Globe, if (row.isSelected) NytheIcons.Check else null, accentColor = if (row.isSelected) scheme.primary else null, iconTint = if (row.isSelected) scheme.primary else semantics.relay, trailingBadge = if (row.isSelected) "Default" else null, grouped = true) { onUpdateDefaultDomain(row.domain) }
                        }
                    }
                }
            }
        }


    }

    if (showAddRecipient) {
        var newEmail by remember { mutableStateOf("") }
        NytheModernDialog("New Recipient", "Enter the email address where your aliases should forward. A 6-digit OTP will be sent.", NytheIcons.Mail, confirmText = "Add Recipient", confirmEnabled = uniffiIsValidEmailInput(newEmail), onConfirm = { val t = newEmail.trim(); showAddRecipient = false; onAddRecipient(t) }, onDismiss = { showAddRecipient = false }) {
            NytheInputField(newEmail, { newEmail = it }, label = "Recipient Email Address", placeholder = "example@proton.me")
        }
    }
    verifyingRecipient?.let { rec ->
        var otpCode by remember { mutableStateOf("") }
        NytheModernDialog("Verify Recipient", "Enter the 6-digit OTP code sent to ${rec.email}:", NytheIcons.ShieldCheck, confirmText = "Verify", confirmEnabled = uniffiIsValidSixDigitOtp(otpCode), onConfirm = { val c = otpCode.trim(); verifyingRecipient = null; onVerifyRecipientOtp(rec.id, c) }, onDismiss = { verifyingRecipient = null }) {
            NytheInputField(otpCode, { otpCode = uniffiExtractDigitsClamped(it, 6u) }, label = "6-Digit OTP Code")
        }
    }
    pgpEditingRecipient?.let { rec ->
        var pgpText by remember(rec) { mutableStateOf(rec.pgpKey) }
        val banner = remember(pgpText) { if (pgpText.isNotBlank()) uniffiPresentPgpSummary(uniffiInspectPgpKey(pgpText)) else null }
        NytheModernDialog("OpenPGP Public Key", "Paste your ASCII-armored PGP public key for ${rec.email}:", NytheIcons.Key, semantics.forwarded, "Save Key", onConfirm = { val clean = pgpText.trim(); pgpEditingRecipient = null; onUpdateRecipientPgp(rec, clean, clean.isNotEmpty(), rec.pgpInline) }, onDismiss = { pgpEditingRecipient = null }, extraDismissAction = if (rec.hasPgpKey) { { TextButton(onClick = { pgpEditingRecipient = null; onUpdateRecipientPgp(rec, "", false, false) }) { Text("Remove", color = scheme.error, fontSize = 13.sp) } } } else null) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                Surface(
                    shape = RoundedCornerShape(10.dp),
                    color = scheme.primary.copy(alpha = 0.16f),
                    border = BorderStroke(0.75.dp, scheme.primary.copy(alpha = 0.7f)),
                    modifier = Modifier.clip(RoundedCornerShape(10.dp)).clickable {
                        val clip = (context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.trim().orEmpty()
                        if (clip.isNotEmpty()) pgpText = clip
                    }
                ) {
                    Text("Paste Key", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.primary, modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp))
                }
            }
            NytheInputField(pgpText, { pgpText = it }, placeholder = "-----BEGIN PGP PUBLIC KEY BLOCK-----", singleLine = false, minLines = 5, maxLines = 9)
            banner?.let { b ->
                val (bg, fg) = resolveSchemaToneContainerPair(b.tone)
                NytheCard(radius = 11.dp, containerColor = bg, contentPadding = PaddingValues(10.dp), spacing = 2.dp) {
                    Text(b.title, fontSize = 12.sp, fontWeight = FontWeight.Bold, color = fg)
                    if (b.detail.isNotBlank()) Text(b.detail, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = fg)
                }
            }
        }
    }
    deletingDomain?.let { dom ->
        NytheModernDialog(
            "Delete Custom Domain?",
            "Removing ${dom.name} will stop alias routing on this custom domain. This action cannot be undone.",
            NytheIcons.Trash,
            scheme.error,
            "Delete",
            true,
            isDestructive = true,
            onConfirm = { val id = dom.id; deletingDomain = null; onDeleteCustomDomain(id) },
            onDismiss = { deletingDomain = null }
        ) {}
    }

    deletingCard?.let { card ->
        var fallbackEmail by remember(card) { mutableStateOf(card.fallbackCandidates.firstOrNull().orEmpty()) }
        NytheModernDialog("Delete Recipient", "Delete recipient ${card.recipient.email}?", NytheIcons.Trash, scheme.error, "Delete", isDestructive = true, onConfirm = { val id = card.recipient.id; deletingCard = null; onDeleteRecipient(id, fallbackEmail) }, onDismiss = { deletingCard = null }) {
            if (card.fallbackCandidates.isNotEmpty()) {
                Text("Fallback recipient for aliases using this address:", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                NytheInputField(fallbackEmail, { fallbackEmail = it }, label = "Fallback Recipient Email")
            }
        }
    }
    if (showAddDomain) {
        var domainInput by remember { mutableStateOf("") }
        NytheModernDialog("Add Custom Domain", "Enter your domain name and configure DNS ownership verification.", NytheIcons.Globe, confirmText = "Add & Configure DNS", confirmEnabled = uniffiCanSubmitCustomDomain(domainInput), onConfirm = { val t = domainInput.trim(); showAddDomain = false; onAddCustomDomain(t) { created -> if (created != null) inspectingDnsDomain = created } }, onDismiss = { showAddDomain = false }) {
            NytheInputField(domainInput, { domainInput = it }, label = "Domain Name", placeholder = "example.net")
            if (dnsConfig.verify.isNotBlank()) {
                NytheCard(radius = 12.dp, containerColor = scheme.surfaceContainerLow, onClick = { copyToClipboard(context, "TXT Record", dnsConfig.verify, "TXT verification value copied") }, contentPadding = PaddingValues(12.dp), spacing = 3.dp) {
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
        NytheModernDialog("DNS Records: ${dom.name}", "Add these Rust-generated DNS records at your registrar (tap to copy):", NytheIcons.Server, confirmText = "Verify DNS", onConfirm = { onVerifyDomainDns(dom.id) }, dismissText = "Close", onDismiss = { inspectingDnsDomain = null }) {
            Column(Modifier.fillMaxWidth().heightIn(max = 320.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                dnsSetup.records.forEach { rec ->
                    NytheCard(radius = 11.dp, containerColor = scheme.surfaceContainerLow, onClick = { copyToClipboard(context, rec.recordType, rec.value) }, contentPadding = PaddingValues(10.dp), spacing = 2.dp) {
                        Text(uniffiDnsRecordTitle(rec.recordType, rec.priorityLabel, rec.host), fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Text(rec.value, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.primary)
                        Text(rec.purpose, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                    }
                }
                if (checks.isNotEmpty()) {
                    HorizontalDivider(color = scheme.outlineVariant.copy(alpha = 0.5f))
                    Text("Verification Status:", fontWeight = FontWeight.SemiBold, fontSize = 12.5.sp)
                    checks.forEach { chk ->
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Icon(if (chk.passed) NytheIcons.CheckCircle else NytheIcons.Alert, null, tint = if (chk.passed) semantics.forwarded else scheme.error, modifier = Modifier.size(15.dp))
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
        NytheModernDialog("${dom.name} Settings", "Configure routing metadata and catch-all behavior.", NytheIcons.Globe, confirmText = "Save", onConfirm = { editingDomain = null; onUpdateCustomDomain(dom, desc, rec, fromName, dom.enabled, dom.catchAll, createAliasAuto) }, onDismiss = { editingDomain = null }) {
            NytheInputField(desc, { desc = it }, label = "Description")
            NytheInputField(fromName, { fromName = it }, label = "From Name")
            NytheInputField(rec, { rec = it }, label = "Default Recipient Email")
            SwitchSettingRow("Auto-Create Alias on Catch-All", null, createAliasAuto) { createAliasAuto = it }
        }
    }
}

@Composable
private fun StatusPill(text: String, color: Color) = NythePillBadge(text, color.copy(alpha = 0.14f), color)

@Composable
private fun SwitchSettingRow(title: String, subtitle: String?, checked: Boolean, onCheckedChange: (Boolean) -> Unit) {
    val scheme = MaterialTheme.colorScheme
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
        Column(Modifier.weight(1f)) {
            Text(title, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
            if (!subtitle.isNullOrBlank()) Text(subtitle, fontSize = 12.sp, color = scheme.onSurfaceVariant)
        }
        Switch(checked, onCheckedChange, colors = nytheSwitchColors())
    }
}
