package dev.nythe.app.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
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
fun RulesAndBlocklistTab(
    rules: List<UiRule>,
    blocklist: List<UiBlocklistItem>,
    recipients: List<UiRecipient> = emptyList(),
    availableRecipients: List<String>,
    isWebSession: Boolean = true,
    onRequestSwitchToWebSession: () -> Unit = {},
    onSaveRule: (String?, String, String, Boolean, Boolean, Boolean, List<UiRuleCondition>, List<UiRuleAction>, Boolean) -> Unit,
    onToggleRuleActive: (UiRule, Boolean) -> Unit,
    onMoveRuleOrder: (ruleId: String, moveUp: Boolean) -> Unit,
    onDeleteRule: (ruleId: String) -> Unit,
    onAddBlocklistItem: (type: String, value: String) -> Unit,
    onDeleteBlocklistItem: (id: String) -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalNytheSemanticColors.current

    if (!isWebSession) {
        Box(Modifier.fillMaxSize().padding(horizontal = 16.dp, vertical = 20.dp), contentAlignment = Alignment.TopCenter) {
            NytheAccessKeyLockedCard(
                "Rules & Blocklist",
                "Access Keys do not grant access to email processing rules or blocklists. Sign in with Email & Password or Passkey for full control.",
                onRequestSwitchToWebSession
            )
        }
        return
    }

    var selectedSection by remember { mutableIntStateOf(0) }
    var editingRule by remember { mutableStateOf<UiRule?>(null) }
    var simulatingRule by remember { mutableStateOf<UiRule?>(null) }
    var isDuplicating by remember { mutableStateOf(false) }
    var showCreateRule by remember { mutableStateOf(false) }
    var showAddBlock by remember { mutableStateOf(false) }
    var deletingRule by remember { mutableStateOf<UiRule?>(null) }
    var deletingBlockItem by remember { mutableStateOf<UiBlocklistItem?>(null) }

    LazyColumn(
        Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        item(key = "rules_blocklist_segmented") {
            NytheSegmentedControl(listOf("Rules", "Blocklist"), selectedSection, { selectedSection = it }, badges = listOf(rules.size, blocklist.size))
        }

        if (selectedSection == 0) {
            item(key = "rules_header") {
                NytheSectionHeader("Email Processing Rules", countBadge = rules.size, actionText = "New Rule") {
                    editingRule = null; isDuplicating = false; showCreateRule = true
                }
            }
            if (rules.isEmpty()) {
                item(key = "rules_empty") {
                    val templates = remember { uniffiPrivacyRuleTemplates() }
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        EmptyStateBox(NytheIcons.Filter, "No rules configured yet", "Start in one tap with a curated privacy template or build your own.", "Custom Rule") {
                            editingRule = null; isDuplicating = false; showCreateRule = true
                        }
                        NytheSectionHeader("1-Tap Privacy Templates", countBadge = templates.size)
                        templates.forEach { tpl ->
                            NytheCard(
                                radius = 16.dp,
                                containerColor = scheme.surfaceContainerLow,
                                borderColor = scheme.outlineVariant.copy(alpha = 0.75f),
                                onClick = {
                                    editingRule = UiRule(
                                        id = "",
                                        createdAt = "",
                                        name = tpl.ruleName,
                                        order = 1,
                                        operator = tpl.operator,
                                        conditions = tpl.conditions,
                                        actions = tpl.actions,
                                        forwards = true,
                                        replies = false,
                                        sends = false,
                                        active = true,
                                        applied = 0,
                                        lastAppliedAt = "",
                                        invalidRecipients = false
                                    )
                                    isDuplicating = false
                                    showCreateRule = true
                                },
                                contentPadding = PaddingValues(horizontal = 14.dp, vertical = 12.dp),
                                spacing = 0.dp
                            ) {
                                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                                    NytheIconBox(NytheIcons.Sparkles, scheme.primary, scheme.primaryContainer.copy(alpha = 0.45f), 36.dp)
                                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                        Text(tpl.title, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                                        Text(tpl.subtitle, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, maxLines = 2, overflow = TextOverflow.Ellipsis)
                                    }
                                    NythePillBadge("Use", scheme.primary, scheme.onPrimary)
                                }
                            }
                        }
                    }
                }
            } else {
                itemsIndexed(rules, key = { _, r -> r.id.ifEmpty { r.name } }, contentType = { _, _ -> "rule_card" }) { index, rule ->
                    val card = remember(rule, index, rules.size, recipients, availableRecipients) {
                        uniffiPresentRuleCard(rule, index.toUInt(), rules.size.toUInt(), recipients, availableRecipients)
                    }
                    var showMenu by remember { mutableStateOf(false) }
                    NytheCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, spacing = 9.dp) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                                NythePillBadge(card.badge, scheme.primaryContainer, scheme.onPrimaryContainer)
                                Spacer(Modifier.width(10.dp))
                                Column(Modifier.weight(1f)) {
                                    Text(rule.name, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                    Text(card.metaLine, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                                }
                            }
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Switch(rule.active, { onToggleRuleActive(rule, it) }, colors = nytheSwitchColors())
                                Box {
                                    IconButton(onClick = { showMenu = true }, modifier = Modifier.size(36.dp)) {
                                        Icon(NytheIcons.More, "Rule Actions", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                                    }
                                    DropdownMenu(showMenu, { showMenu = false }, shape = RoundedCornerShape(14.dp), containerColor = scheme.surfaceContainerHigh) {
                                        DropdownMenuItem({ Text("Simulate Rule in Rust", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.Play, null, tint = scheme.secondary, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; simulatingRule = rule })
                                        DropdownMenuItem({ Text("Edit Rule", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.Edit, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; editingRule = rule; isDuplicating = false })
                                        DropdownMenuItem({ Text("Duplicate Rule", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.Copy, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; editingRule = rule; isDuplicating = true })
                                        if (card.canMoveUp) DropdownMenuItem({ Text("Move Up Priority", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.ArrowUp, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; onMoveRuleOrder(rule.id, true) })
                                        if (card.canMoveDown) DropdownMenuItem({ Text("Move Down Priority", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.ArrowDown, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; onMoveRuleOrder(rule.id, false) })
                                        HorizontalDivider(color = scheme.outlineVariant.copy(alpha = 0.35f))
                                        DropdownMenuItem({ Text("Delete Rule", fontSize = 13.5.sp, color = scheme.error) }, leadingIcon = { Icon(NytheIcons.Trash, null, tint = scheme.error, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; deletingRule = rule })
                                    }
                                }
                            }
                        }
                        card.conditionLines.forEach { line ->
                            Surface(shape = RoundedCornerShape(9.dp), color = scheme.surfaceContainerHigh.copy(alpha = 0.7f), modifier = Modifier.fillMaxWidth()) {
                                Text(line, fontSize = 12.sp, color = scheme.onSurface, modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp))
                            }
                        }
                        card.actionLines.forEach { line ->
                            Surface(shape = RoundedCornerShape(9.dp), color = scheme.primaryContainer, modifier = Modifier.fillMaxWidth()) {
                                Text(line, fontSize = 12.sp, fontWeight = FontWeight.Medium, color = scheme.onPrimaryContainer, modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp))
                            }
                        }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                            Surface(onClick = { simulatingRule = rule }, shape = RoundedCornerShape(8.dp), color = scheme.surfaceContainerHigh, border = BorderStroke(0.75.dp, scheme.outlineVariant)) {
                                Row(Modifier.padding(horizontal = 10.dp, vertical = 5.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                                    Icon(NytheIcons.Science, null, tint = semantics.lab, modifier = Modifier.size(14.dp))
                                    Text("Test Rule in Rust", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                                }
                            }
                        }
                    }
                }
            }
        } else {
            item(key = "blocklist_header") {
                NytheSectionHeader("Blocked Senders & Domains", countBadge = blocklist.size, actionText = if (blocklist.isNotEmpty()) "Add Block" else null) { showAddBlock = true }
            }
            if (blocklist.isEmpty()) {
                item(key = "blocklist_empty") {
                    EmptyStateBox(NytheIcons.Ban, "Your blocklist is empty", "Block unwanted sender emails or entire domains.", "Block Email or Domain") { showAddBlock = true }
                }
            } else {
                itemsIndexed(blocklist, key = { _, b -> b.id.ifEmpty { b.value } }, contentType = { _, _ -> "blocklist_card" }) { _, item ->
                    val meta = remember(item) { uniffiPresentBlocklistMeta(item) }
                    NytheCard(containerColor = scheme.surfaceContainerLow, contentPadding = PaddingValues(horizontal = 15.dp, vertical = 12.dp)) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                                NytheIconBox(if (item.type == "domain") NytheIcons.Globe else NytheIcons.AtSign, scheme.error, scheme.errorContainer.copy(alpha = 0.45f))
                                Spacer(Modifier.width(12.dp))
                                Column {
                                    Text(item.value, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                                    Text(meta, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                                }
                            }
                            IconButton(onClick = { deletingBlockItem = item }, modifier = Modifier.size(48.dp)) {
                                Icon(NytheIcons.Trash, "Remove", tint = scheme.error, modifier = Modifier.size(18.dp))
                            }
                        }
                    }
                }
            }
        }
    }

    deletingRule?.let { rule ->
        NytheModernDialog(
            "Delete Rule?",
            "Delete rule '${rule.name}'? This action cannot be undone.",
            NytheIcons.Trash,
            scheme.error,
            "Delete",
            true,
            isDestructive = true,
            onConfirm = { val id = rule.id; deletingRule = null; onDeleteRule(id) },
            onDismiss = { deletingRule = null }
        ) {}
    }

    deletingBlockItem?.let { item ->
        NytheModernDialog(
            "Remove Blocklist Entry?",
            "Allow emails from ${item.value} again?",
            NytheIcons.Trash,
            scheme.error,
            "Remove",
            true,
            isDestructive = true,
            onConfirm = { val id = item.id; deletingBlockItem = null; onDeleteBlocklistItem(id) },
            onDismiss = { deletingBlockItem = null }
        ) {}
    }

    if (showAddBlock) {
        var blockType by remember { mutableStateOf("email") }
        var blockValue by remember { mutableStateOf("") }
        NytheModernDialog("Block Email or Domain", "Incoming emails matching this sender or domain will be rejected automatically.", NytheIcons.Ban, scheme.error, "Block", uniffiValidateBlocklistEntry(blockType, blockValue), isDestructive = true, onConfirm = { val t = blockType; val v = blockValue.trim(); showAddBlock = false; onAddBlocklistItem(t, v) }, onDismiss = { showAddBlock = false }) {
            NytheSegmentedControl(listOf("Email Address", "Domain"), if (blockType == "email") 0 else 1, { blockType = if (it == 0) "email" else "domain" }, compact = true)
            NytheInputField(blockValue, { blockValue = it }, label = if (blockType == "domain") "Domain (e.g. spam.com)" else "Email (e.g. info@spam.com)")
        }
    }

    simulatingRule?.let { rule ->
        val card = remember(rule) { uniffiPresentRuleCard(rule, 0u, 1u, emptyList(), emptyList()) }
        var simSender by remember(rule) { mutableStateOf("newsletter@promo.example.com") }
        var simSubject by remember(rule) { mutableStateOf(card.defaultSimSubject) }
        var simAlias by remember(rule) { mutableStateOf("vault.alias@example.net") }
        var simMailingList by remember(rule) { mutableStateOf(true) }
        var simAttachments by remember(rule) { mutableStateOf(false) }

        val verdict = remember(rule, simSender, simSubject, simAlias, simMailingList, simAttachments) {
            uniffiSimulateRuleTyped(rule, RuleSimulationInputRecord(simSender, "Simulated Sender", simSubject, simAlias, "", simMailingList, simAttachments, simAlias.startsWith("*")))
        }
        NytheModernDialog("Rust Rule Simulator: ${rule.name}", "Evaluate a sample incoming email offline in Rust:", NytheIcons.Science, semantics.lab, dismissText = "Close", onDismiss = { simulatingRule = null }) {
            NytheInputField(simSender, { simSender = it }, label = "Sample Sender Email")
            NytheInputField(simSubject, { simSubject = it }, label = "Sample Subject Line")
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(simMailingList, { simMailingList = !simMailingList }, shape = RoundedCornerShape(9.dp), label = { Text("Mailing List", fontSize = 12.sp) })
                FilterChip(simAttachments, { simAttachments = !simAttachments }, shape = RoundedCornerShape(9.dp), label = { Text("Has Attachments", fontSize = 12.sp) })
            }
            val simView = uniffiPresentRuleSimVerdict(verdict.matched, verdict.matchedConditions, verdict.totalConditions, verdict.effectSummaries, rule.actions.size.toUInt())
            val (bg, fg) = resolveSchemaToneContainerPair(simView.tone)
            NytheCard(radius = 12.dp, containerColor = bg, contentPadding = PaddingValues(12.dp), spacing = 4.dp) {
                Text(simView.headline, fontSize = 12.5.sp, fontWeight = FontWeight.Bold, color = fg)
                simView.detailLine?.let { Text(it, fontSize = 12.sp, color = fg) }
            }
        }
    }

    if (showCreateRule || editingRule != null) {
        RuleEditorBottomSheet(
            initialRule = editingRule, duplicateMode = isDuplicating, recipients = recipients, availableRecipients = availableRecipients,
            onDismiss = { showCreateRule = false; editingRule = null; isDuplicating = false },
            onSave = { id, n, op, fw, rp, sn, c, a, act -> showCreateRule = false; editingRule = null; isDuplicating = false; onSaveRule(id, n, op, fw, rp, sn, c, a, act) }
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun RuleEditorBottomSheet(
    initialRule: UiRule?, duplicateMode: Boolean, recipients: List<UiRecipient>, availableRecipients: List<String>,
    onDismiss: () -> Unit,
    onSave: (String?, String, String, Boolean, Boolean, Boolean, List<UiRuleCondition>, List<UiRuleAction>, Boolean) -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    var name by remember(initialRule, duplicateMode) {
        val init = if (initialRule != null && duplicateMode) uniffiPresentRuleCard(initialRule, 0u, 1u, emptyList(), emptyList()).duplicateName else initialRule?.name.orEmpty()
        mutableStateOf(init)
    }
    var operator by remember(initialRule) { mutableStateOf(initialRule?.operator ?: "AND") }
    var forwards by remember(initialRule) { mutableStateOf(initialRule?.forwards ?: true) }
    var replies by remember(initialRule) { mutableStateOf(initialRule?.replies ?: false) }
    var sends by remember(initialRule) { mutableStateOf(initialRule?.sends ?: false) }
    var conditions by remember(initialRule) { mutableStateOf(initialRule?.conditions?.ifEmpty { null } ?: listOf(UiRuleCondition("subject", "contains", emptyList()))) }
    var actions by remember(initialRule) { mutableStateOf(initialRule?.actions?.filter { it.type != "stop" }?.ifEmpty { null } ?: listOf(UiRuleAction("block", ""))) }
    var stopProcessing by remember(initialRule) { mutableStateOf(initialRule?.actions?.any { it.type == "stop" } ?: false) }
    var pickCondIdx by remember { mutableStateOf<Int?>(null) }
    var pickMatchIdx by remember { mutableStateOf<Int?>(null) }
    var pickActionIdx by remember { mutableStateOf<Int?>(null) }

    val verifiedRecipients = remember(recipients, availableRecipients) { uniffiPresentVerifiedRecipients(recipients, availableRecipients) }
    val draft = remember(name, operator, forwards, replies, sends, conditions, actions, stopProcessing) {
        uniffiValidateRuleDraft(name, operator, forwards, replies, sends, conditions, actions, stopProcessing)
    }

    val isNew = initialRule == null || duplicateMode || initialRule.id.isBlank()

    NytheSheetScaffold(if (isNew) "New Rule" else "Edit Rule", onDismiss = onDismiss) {
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            if (isNew) {
                val quickTemplates = remember { uniffiRuleQuickTemplates() }
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("Quick Templates", style = MaterialTheme.typography.labelMedium, color = scheme.onSurfaceVariant)
                    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        quickTemplates.forEach { tpl ->
                            val active = name == tpl.name
                            Surface(
                                shape = CircleShape,
                                color = if (active) scheme.primary.copy(alpha = 0.16f) else scheme.surfaceContainerLow,
                                border = BorderStroke(0.75.dp, if (active) scheme.primary else scheme.outlineVariant.copy(alpha = 0.55f)),
                                modifier = Modifier.clip(CircleShape).clickable {
                                    name = tpl.name
                                    forwards = tpl.forwards
                                    replies = tpl.replies
                                    sends = tpl.sends
                                    operator = if (tpl.operatorAnd) "AND" else "OR"
                                    conditions = listOf(UiRuleCondition(tpl.conditionField, tpl.conditionMatch, uniffiParseCsvItems(tpl.conditionValues)))
                                    actions = listOf(UiRuleAction(tpl.actionType, tpl.actionValue))
                                }
                            ) {
                                Text(tpl.label, fontSize = 12.sp, fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium, color = if (active) scheme.primary else scheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 12.dp, vertical = 7.dp))
                            }
                        }
                    }
                }
            }
            NytheInputField(name, { name = it.take(50) }, label = "Rule Name", placeholder = "e.g. Block Marketing Newsletters")
            Text("Apply to Email Types", style = MaterialTheme.typography.labelLarge, color = scheme.onSurfaceVariant)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(forwards, { forwards = !forwards }, label = { Text("Forwards", fontSize = 12.5.sp) }, shape = RoundedCornerShape(10.dp))
                FilterChip(replies, { replies = !replies }, label = { Text("Replies", fontSize = 12.5.sp) }, shape = RoundedCornerShape(10.dp))
                FilterChip(sends, { sends = !sends }, label = { Text("Sends", fontSize = 12.5.sp) }, shape = RoundedCornerShape(10.dp))
            }
            NytheSegmentedControl(listOf("AND (All Conditions)", "OR (Any Condition)"), if (operator == "AND") 0 else 1, { operator = if (it == 0) "AND" else "OR" })

            NytheSectionHeader("Conditions (${conditions.size}/5)", actionText = if (conditions.size < 5) "+ Add Condition" else null) {
                if (conditions.size < 5) conditions = conditions + UiRuleCondition("subject", "contains", emptyList())
            }
            conditions.forEachIndexed { idx, cond ->
                val isBool = NytheRuleCatalog.booleanConditionTypes.contains(cond.type)
                NytheCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text(if (idx == 0) "IF" else operator, fontWeight = FontWeight.Bold, fontSize = 12.sp, color = scheme.primary)
                        if (conditions.size > 1) IconButton(onClick = { conditions = conditions.filterIndexed { i, _ -> i != idx } }, modifier = Modifier.size(28.dp)) { Icon(NytheIcons.Close, "Remove Condition", Modifier.size(16.dp)) }
                    }
                    if (!isBool) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            NythePickerRow(NytheRuleCatalog.conditionLabel(cond.type), modifier = Modifier.weight(1f)) { pickCondIdx = idx }
                            NythePickerRow(NytheRuleCatalog.matchLabel(cond.match.ifEmpty { "contains" }), modifier = Modifier.weight(0.85f)) { pickMatchIdx = idx }
                        }
                        NytheInputField(cond.values.joinToString(", "), { raw ->
                            conditions = conditions.toMutableList().also { it[idx] = cond.copy(values = uniffiParseCsvItems(raw)) }
                        }, label = "Values (comma-separated)", placeholder = "newsletter, promo@example.com")
                    } else {
                        NythePickerRow("If: ${NytheRuleCatalog.conditionLabel(cond.type)}") { pickCondIdx = idx }
                    }
                }
            }

            NytheSectionHeader("Actions (${actions.size}/5)", actionText = if (actions.size < 5) "+ Add Action" else null) {
                if (actions.size < 5) actions = actions + UiRuleAction("replace_subject", "")
            }
            actions.forEachIndexed { idx, act ->
                NytheCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text(if (idx == 0) "THEN" else "AND", fontWeight = FontWeight.Bold, fontSize = 12.sp, color = scheme.primary)
                        if (actions.size > 1) IconButton(onClick = { actions = actions.filterIndexed { i, _ -> i != idx } }, modifier = Modifier.size(28.dp)) { Icon(NytheIcons.Close, "Remove Action", Modifier.size(16.dp)) }
                    }
                    NythePickerRow("Action: ${NytheRuleCatalog.actionLabel(act.type)}") { pickActionIdx = idx }
                    if (act.type == "forward_to") {
                        if (verifiedRecipients.isNotEmpty()) {
                            val currentIds = uniffiParseCsvItems(act.value).toSet()
                            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                verifiedRecipients.forEach { opt ->
                                    val checked = opt.key in currentIds || opt.label in currentIds
                                    FilterChip(checked, onClick = {
                                        val cleaned = if (checked && opt.label in currentIds) uniffiToggleCsvItem(act.value, opt.label, false) else act.value
                                        val updated = uniffiToggleCsvItem(cleaned, opt.key, false)
                                        actions = actions.toMutableList().also { it[idx] = act.copy(value = updated) }
                                    }, shape = RoundedCornerShape(10.dp), label = { Text(opt.label, fontSize = 12.sp) })
                                }
                            }
                        } else Text("No verified recipients found.", fontSize = 12.sp, color = scheme.error)
                    } else if (NytheRuleCatalog.textValueActions.contains(act.type)) {
                        NytheInputField(act.value, { v -> actions = actions.toMutableList().also { it[idx] = act.copy(value = v.take(100)) } }, label = uniffiPresentRuleActionInputLabel(act.type))
                    }
                }
            }

            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Stop processing more rules when this rule matches", fontSize = 13.sp, color = scheme.onSurfaceVariant, modifier = Modifier.weight(1f))
                Checkbox(stopProcessing, { stopProcessing = it })
            }

            NythePrimaryButton(
                text = if (isNew) "Create Rule" else "Save Changes",
                enabled = draft.valid,
                onClick = { onSave(if (isNew) null else initialRule.id, draft.name, draft.operator, forwards, replies, sends, draft.conditions, draft.actions, initialRule?.active ?: true) },
                modifier = Modifier.fillMaxWidth(), height = 48.dp
            )
        }
    }

    pickCondIdx?.let { idx ->
        NytheOptionPickerDialog("Select Condition (IF)", "Choose which email field to inspect.", NytheRuleCatalog.conditionTypes, conditions[idx].type, { sel ->
            conditions = conditions.toMutableList().also { it[idx] = UiRuleCondition(sel, if (sel in NytheRuleCatalog.booleanConditionTypes) "" else "contains", emptyList()) }
            pickCondIdx = null
        }, { pickCondIdx = null })
    }
    pickMatchIdx?.let { idx ->
        NytheOptionPickerDialog("Select Match Type", "Choose how the value should be matched.", NytheRuleCatalog.matchTypes, conditions[idx].match.ifEmpty { "contains" }, { sel ->
            conditions = conditions.toMutableList().also { it[idx] = conditions[idx].copy(matchType = sel) }
            pickMatchIdx = null
        }, { pickMatchIdx = null })
    }
    pickActionIdx?.let { idx ->
        NytheOptionPickerDialog("Select Action (THEN)", "Choose the action to execute.", NytheRuleCatalog.actionTypes, actions[idx].type, { sel ->
            actions = actions.toMutableList().also { it[idx] = UiRuleAction(sel, "") }
            pickActionIdx = null
        }, { pickActionIdx = null })
    }
}
