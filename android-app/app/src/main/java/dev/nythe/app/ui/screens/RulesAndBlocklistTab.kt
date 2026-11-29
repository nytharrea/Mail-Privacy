package dev.nythe.app.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.uniffi.RuleSimulationInputRecord
import dev.nythe.app.core.uniffi.uniffiSimulateRuleTyped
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
    onSaveRule: (
        ruleId: String?,
        name: String,
        operator: String,
        forwards: Boolean,
        replies: Boolean,
        sends: Boolean,
        conditions: List<UiRuleCondition>,
        actions: List<UiRuleAction>,
        active: Boolean
    ) -> Unit,
    onToggleRuleActive: (UiRule, Boolean) -> Unit,
    onMoveRuleOrder: (ruleId: String, moveUp: Boolean) -> Unit,
    onDeleteRule: (ruleId: String) -> Unit,
    onAddBlocklistItem: (type: String, value: String) -> Unit,
    onDeleteBlocklistItem: (id: String) -> Unit,
    onRefresh: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalNytheSemanticColors.current

    if (!isWebSession) {
        Box(Modifier.fillMaxSize().padding(horizontal = 16.dp, vertical = 20.dp), contentAlignment = Alignment.TopCenter) {
            NytheAccessKeyLockedCard(
                featureTitle = "Rules & Blocklist",
                detail = "Access Keys do not grant access to email processing rules or blocklists. Sign in with Email & Password or Passkey for full control.",
                onSignOutToSwitch = onRequestSwitchToWebSession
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

    val recipientIdToEmail = remember(recipients, availableRecipients) {
        buildMap {
            recipients.forEach { r ->
                if (r.id.isNotBlank()) put(r.id, r.email)
                if (r.email.isNotBlank()) put(r.email, r.email)
            }
            availableRecipients.forEach { put(it, it) }
        }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        item(key = "rules_blocklist_segmented") {
            NytheSegmentedControl(
                options = listOf("Rules", "Blocklist"),
                selectedIndex = selectedSection,
                onSelect = { selectedSection = it },
                badges = listOf(rules.size, blocklist.size)
            )
        }

        if (selectedSection == 0) {
            item(key = "rules_header") {
                NytheSectionHeader("Email Processing Rules", countBadge = rules.size, actionText = "New Rule", onActionClick = {
                    editingRule = null; isDuplicating = false; showCreateRule = true
                })
            }
            if (rules.isEmpty()) {
                item(key = "rules_empty") {
                    EmptyStateBox(NytheIcons.Filter, "No rules configured yet", "Create rules to automatically block, forward, replace subjects, or strip attachments.", "Create Rule") {
                        editingRule = null; isDuplicating = false; showCreateRule = true
                    }
                }
            } else {
                itemsIndexed(rules, key = { _, r -> r.id.ifEmpty { r.name } }, contentType = { _, _ -> "rule_card" }) { index, rule ->
                    var showMenu by remember { mutableStateOf(false) }
                    NytheCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, spacing = 9.dp) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                                NythePillBadge("#${index + 1}", scheme.primaryContainer, scheme.onPrimaryContainer)
                                Spacer(Modifier.width(10.dp))
                                Column(Modifier.weight(1f)) {
                                    Text(rule.name, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                    val relays = listOfNotNull("Forwards".takeIf { rule.forwards }, "Replies".takeIf { rule.replies }, "Sends".takeIf { rule.sends }).joinToString(", ")
                                    Text("Applied ${rule.applied}× · $relays", fontSize = 12.sp, color = scheme.onSurfaceVariant)
                                }
                            }
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Switch(checked = rule.active, onCheckedChange = { onToggleRuleActive(rule, it) }, colors = nytheSwitchColors())
                                Box {
                                    IconButton(onClick = { showMenu = true }, modifier = Modifier.size(36.dp)) {
                                        Icon(NytheIcons.More, "Rule Actions", tint = scheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                                    }
                                    DropdownMenu(expanded = showMenu, onDismissRequest = { showMenu = false }, shape = RoundedCornerShape(14.dp), containerColor = scheme.surfaceContainerHigh) {
                                        DropdownMenuItem(text = { Text("Simulate Rule in Rust", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.Play, null, tint = scheme.secondary, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; simulatingRule = rule })
                                        DropdownMenuItem(text = { Text("Edit Rule", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.Edit, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; editingRule = rule; isDuplicating = false })
                                        DropdownMenuItem(text = { Text("Duplicate Rule", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.Copy, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; editingRule = rule; isDuplicating = true })
                                        if (index > 0) DropdownMenuItem(text = { Text("Move Up Priority", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.ArrowUp, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; onMoveRuleOrder(rule.id, true) })
                                        if (index < rules.lastIndex) DropdownMenuItem(text = { Text("Move Down Priority", fontSize = 13.5.sp) }, leadingIcon = { Icon(NytheIcons.ArrowDown, null, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; onMoveRuleOrder(rule.id, false) })
                                        HorizontalDivider(color = scheme.outlineVariant.copy(alpha = 0.35f))
                                        DropdownMenuItem(text = { Text("Delete Rule", fontSize = 13.5.sp, color = scheme.error) }, leadingIcon = { Icon(NytheIcons.Trash, null, tint = scheme.error, modifier = Modifier.size(18.dp)) }, onClick = { showMenu = false; onDeleteRule(rule.id) })
                                    }
                                }
                            }
                        }

                        rule.conditions.forEachIndexed { cIdx, cond ->
                            val isBool = NytheRuleCatalog.booleanConditionTypes.contains(cond.type)
                            val line = buildString {
                                append(if (cIdx == 0) "IF " else "${rule.operator} ")
                                append(NytheRuleCatalog.conditionLabel(cond.type))
                                if (!isBool) {
                                    append(" · ").append(NytheRuleCatalog.matchLabel(cond.match))
                                    if (cond.values.isNotEmpty()) append(" → \"${cond.values.joinToString(", ")}\"")
                                }
                            }
                            Surface(shape = RoundedCornerShape(9.dp), color = scheme.surfaceContainerHigh.copy(alpha = 0.7f), modifier = Modifier.fillMaxWidth()) {
                                Text(line, fontSize = 12.sp, color = scheme.onSurface, modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp))
                            }
                        }

                        rule.actions.forEach { act ->
                            val displayVal = if (act.type == "forward_to") {
                                act.value.split(",").map { it.trim() }.filter { it.isNotEmpty() }.joinToString(", ") { recipientIdToEmail[it] ?: it }
                            } else act.value
                            val line = buildString {
                                append("THEN ").append(NytheRuleCatalog.actionLabel(act.type))
                                if (displayVal.isNotBlank() && displayVal != "true") append(" → \"$displayVal\"")
                            }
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
                NytheSectionHeader("Blocked Senders & Domains", countBadge = blocklist.size, actionText = "Add Block", onActionClick = { showAddBlock = true })
            }
            if (blocklist.isEmpty()) {
                item(key = "blocklist_empty") {
                    EmptyStateBox(NytheIcons.Ban, "Your blocklist is empty", "Block unwanted sender emails or entire domains.", "Block Email or Domain") { showAddBlock = true }
                }
            } else {
                itemsIndexed(blocklist, key = { _, b -> b.id.ifEmpty { b.value } }, contentType = { _, _ -> "blocklist_card" }) { _, item ->
                    NytheCard(containerColor = scheme.surfaceContainerLow, contentPadding = PaddingValues(horizontal = 15.dp, vertical = 12.dp)) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                                NytheIconBox(if (item.type == "domain") NytheIcons.Globe else NytheIcons.AtSign, scheme.error, scheme.errorContainer.copy(alpha = 0.45f))
                                Spacer(Modifier.width(12.dp))
                                Column {
                                    Text(item.value, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                                    val meta = buildString {
                                        append(if (item.type == "domain") "Domain" else "Email Address")
                                        append(" · Blocked: ${item.blocked}")
                                        if (item.createdAt.isNotBlank()) append(" · ${formatIsoDateShort(item.createdAt)}")
                                    }
                                    Text(meta, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                                }
                            }
                            IconButton(onClick = { onDeleteBlocklistItem(item.id) }, modifier = Modifier.size(48.dp)) {
                                Icon(NytheIcons.Trash, "Remove", tint = scheme.error, modifier = Modifier.size(18.dp))
                            }
                        }
                    }
                }
            }
        }
    }

    if (showAddBlock) {
        var blockType by remember { mutableStateOf("email") }
        var blockValue by remember { mutableStateOf("") }
        NytheModernDialog("Block Email or Domain", "Incoming emails matching this sender or domain will be rejected automatically.", icon = NytheIcons.Ban, iconTint = scheme.error, confirmText = "Block", confirmEnabled = blockValue.trim().isNotEmpty(), isDestructive = true, onConfirm = { val t = blockType; val v = blockValue.trim(); showAddBlock = false; onAddBlocklistItem(t, v) }, onDismiss = { showAddBlock = false }) {
            NytheSegmentedControl(listOf("Email Address", "Domain"), if (blockType == "email") 0 else 1, { blockType = if (it == 0) "email" else "domain" }, compact = true)
            NytheInputField(blockValue, { blockValue = it }, label = if (blockType == "domain") "Domain (e.g. spam.com)" else "Email (e.g. info@spam.com)")
        }
    }

    simulatingRule?.let { rule ->
        var simSender by remember(rule) { mutableStateOf("newsletter@promo.example.com") }
        var simSubject by remember(rule) { mutableStateOf(rule.conditions.firstOrNull { it.type == "subject" }?.values?.firstOrNull() ?: "Weekly Promotional Offer") }
        var simAlias by remember(rule) { mutableStateOf("vault.alias@example.net") }
        var simMailingList by remember(rule) { mutableStateOf(true) }
        var simAttachments by remember(rule) { mutableStateOf(false) }

        val verdict = remember(rule, simSender, simSubject, simAlias, simMailingList, simAttachments) {
            uniffiSimulateRuleTyped(
                rule = rule,
                input = RuleSimulationInputRecord(
                    senderEmail = simSender,
                    senderName = "Simulated Sender",
                    subject = simSubject,
                    aliasEmail = simAlias,
                    aliasDescription = "",
                    isMailingList = simMailingList,
                    hasAttachments = simAttachments,
                    aliasIsWildcard = simAlias.startsWith("*")
                )
            )
        }

        NytheModernDialog("Rust Rule Simulator: ${rule.name}", "Evaluate a sample incoming email offline in Rust:", icon = NytheIcons.Science, iconTint = semantics.lab, dismissText = "Close", onDismiss = { simulatingRule = null }) {
            NytheInputField(simSender, { simSender = it }, label = "Sample Sender Email")
            NytheInputField(simSubject, { simSubject = it }, label = "Sample Subject Line")
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(selected = simMailingList, onClick = { simMailingList = !simMailingList }, shape = RoundedCornerShape(9.dp), label = { Text("Mailing List", fontSize = 12.sp) })
                FilterChip(selected = simAttachments, onClick = { simAttachments = !simAttachments }, shape = RoundedCornerShape(9.dp), label = { Text("Has Attachments", fontSize = 12.sp) })
            }
            val (bg, fg) = if (verdict.matched) semantics.forwardedContainer to semantics.onForwardedContainer else semantics.pausedContainer to semantics.onPausedContainer
            NytheCard(radius = 12.dp, containerColor = bg, contentPadding = PaddingValues(12.dp), spacing = 4.dp) {
                Text(if (verdict.matched) "Rule Matched (${verdict.matchedConditions}/${verdict.totalConditions})" else "No Match (${verdict.matchedConditions}/${verdict.totalConditions})", fontSize = 12.5.sp, fontWeight = FontWeight.Bold, color = fg)
                if (verdict.matched) {
                    val summary = verdict.effectSummaries.ifEmpty { listOf("${rule.actions.size} rule action(s)") }.joinToString(" · ")
                    Text("Executed: $summary", fontSize = 12.sp, color = fg)
                }
            }
        }
    }

    if (showCreateRule || editingRule != null) {
        RuleEditorBottomSheet(
            initialRule = editingRule,
            duplicateMode = isDuplicating,
            recipients = recipients,
            availableRecipients = availableRecipients,
            onDismiss = { showCreateRule = false; editingRule = null; isDuplicating = false },
            onSave = { id, name, op, fw, rp, sn, conds, acts, act ->
                showCreateRule = false; editingRule = null; isDuplicating = false
                onSaveRule(id, name, op, fw, rp, sn, conds, acts, act)
            }
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun RuleEditorBottomSheet(
    initialRule: UiRule?,
    duplicateMode: Boolean,
    recipients: List<UiRecipient>,
    availableRecipients: List<String>,
    onDismiss: () -> Unit,
    onSave: (String?, String, String, Boolean, Boolean, Boolean, List<UiRuleCondition>, List<UiRuleAction>, Boolean) -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    var name by remember(initialRule, duplicateMode) {
        val base = initialRule?.name ?: ""
        mutableStateOf(if (duplicateMode && base.isNotEmpty()) "${base.take(43).trimEnd()} (copy)" else base)
    }
    var operator by remember(initialRule) { mutableStateOf(initialRule?.operator ?: "AND") }
    var forwards by remember(initialRule) { mutableStateOf(initialRule?.forwards ?: true) }
    var replies by remember(initialRule) { mutableStateOf(initialRule?.replies ?: false) }
    var sends by remember(initialRule) { mutableStateOf(initialRule?.sends ?: false) }
    var conditions by remember(initialRule) {
        mutableStateOf(initialRule?.conditions?.ifEmpty { null } ?: listOf(UiRuleCondition("subject", "contains", emptyList())))
    }
    var actions by remember(initialRule) {
        mutableStateOf(initialRule?.actions?.filter { it.type != "stop" }?.ifEmpty { null } ?: listOf(UiRuleAction("block", "")))
    }
    var stopProcessing by remember(initialRule) { mutableStateOf(initialRule?.actions?.any { it.type == "stop" } ?: false) }
    var pickCondIdx by remember { mutableStateOf<Int?>(null) }
    var pickMatchIdx by remember { mutableStateOf<Int?>(null) }
    var pickActionIdx by remember { mutableStateOf<Int?>(null) }

    val verifiedRecipients = remember(recipients, availableRecipients) {
        val real = recipients.filter { it.isActive && !it.id.startsWith("fallback_") && !it.id.startsWith("default_") }
        if (real.isNotEmpty()) real.map { it.id to it.email } else availableRecipients.map { it to it }
    }
    val isValid = remember(name, forwards, replies, sends, conditions, actions) {
        name.trim().isNotEmpty() && (forwards || replies || sends) &&
            conditions.all { c -> NytheRuleCatalog.booleanConditionTypes.contains(c.type) || c.values.any { it.isNotBlank() } } &&
            actions.all { a -> a.type !in setOf("replace_subject", "set_display_name", "forward_to") || a.value.isNotBlank() }
    }

    NytheSheetScaffold(title = if (initialRule == null || duplicateMode) "New Rule" else "Edit Rule", onDismiss = onDismiss) {
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            NytheInputField(name, { name = it.take(50) }, label = "Rule Name", placeholder = "e.g. Block Marketing Newsletters")
            Text("Apply to Email Types", style = MaterialTheme.typography.labelLarge, color = scheme.onSurfaceVariant)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(forwards, { forwards = !forwards }, label = { Text("Forwards", fontSize = 12.5.sp) }, shape = RoundedCornerShape(10.dp))
                FilterChip(replies, { replies = !replies }, label = { Text("Replies", fontSize = 12.5.sp) }, shape = RoundedCornerShape(10.dp))
                FilterChip(sends, { sends = !sends }, label = { Text("Sends", fontSize = 12.5.sp) }, shape = RoundedCornerShape(10.dp))
            }
            NytheSegmentedControl(listOf("AND (All Conditions)", "OR (Any Condition)"), if (operator == "AND") 0 else 1, { operator = if (it == 0) "AND" else "OR" })

            NytheSectionHeader("Conditions (${conditions.size}/5)", actionText = if (conditions.size < 5) "+ Add Condition" else null, onActionClick = {
                if (conditions.size < 5) conditions = conditions + UiRuleCondition("subject", "contains", emptyList())
            })
            conditions.forEachIndexed { idx, cond ->
                val isBool = NytheRuleCatalog.booleanConditionTypes.contains(cond.type)
                NytheCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text(if (idx == 0) "IF" else operator, fontWeight = FontWeight.Bold, fontSize = 12.sp, color = scheme.primary)
                        if (conditions.size > 1) IconButton(onClick = { conditions = conditions.filterIndexed { i, _ -> i != idx } }, modifier = Modifier.size(28.dp)) { Icon(NytheIcons.Close, "Remove Condition", Modifier.size(16.dp)) }
                    }
                    NythePickerRow("If: ${NytheRuleCatalog.conditionLabel(cond.type)}") { pickCondIdx = idx }
                    if (!isBool) {
                        NythePickerRow("Match: ${NytheRuleCatalog.matchLabel(cond.match.ifEmpty { "contains" })}") { pickMatchIdx = idx }
                        NytheInputField(cond.values.joinToString(", "), { raw ->
                            val split = raw.split(",").map { it.trim() }.filter { it.isNotEmpty() }
                            conditions = conditions.toMutableList().also { it[idx] = cond.copy(values = split) }
                        }, label = "Values (comma-separated)", placeholder = "newsletter, promo@example.com")
                    }
                }
            }

            NytheSectionHeader("Actions (${actions.size}/5)", actionText = if (actions.size < 5) "+ Add Action" else null, onActionClick = {
                if (actions.size < 5) actions = actions + UiRuleAction("replace_subject", "")
            })
            actions.forEachIndexed { idx, act ->
                val needsText = NytheRuleCatalog.textValueActions.contains(act.type)
                NytheCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text(if (idx == 0) "THEN" else "AND", fontWeight = FontWeight.Bold, fontSize = 12.sp, color = scheme.primary)
                        if (actions.size > 1) IconButton(onClick = { actions = actions.filterIndexed { i, _ -> i != idx } }, modifier = Modifier.size(28.dp)) { Icon(NytheIcons.Close, "Remove Action", Modifier.size(16.dp)) }
                    }
                    NythePickerRow("Action: ${NytheRuleCatalog.actionLabel(act.type)}") { pickActionIdx = idx }
                    if (act.type == "forward_to") {
                        if (verifiedRecipients.isNotEmpty()) {
                            val currentIds = act.value.split(",").map { it.trim() }.filter { it.isNotEmpty() }.toSet()
                            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                verifiedRecipients.forEach { (recId, recEmail) ->
                                    val checked = recId in currentIds || recEmail in currentIds
                                    FilterChip(checked, onClick = {
                                        val next = currentIds.toMutableSet()
                                        if (checked) { next.remove(recId); next.remove(recEmail) } else next.add(recId)
                                        actions = actions.toMutableList().also { it[idx] = act.copy(value = next.joinToString(",")) }
                                    }, shape = RoundedCornerShape(10.dp), label = { Text(recEmail, fontSize = 12.sp) })
                                }
                            }
                        } else Text("No verified recipients found.", fontSize = 12.sp, color = scheme.error)
                    } else if (needsText) {
                        val lbl = when (act.type) {
                            "replace_subject" -> "Replacement Subject (use {subject} for original)"
                            "set_display_name" -> "Sender Display Name"
                            else -> "Alias Description"
                        }
                        NytheInputField(act.value, { v -> actions = actions.toMutableList().also { it[idx] = act.copy(value = v.take(100)) } }, label = lbl)
                    }
                }
            }

            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Stop processing more rules when this rule matches", fontSize = 13.sp, color = scheme.onSurfaceVariant, modifier = Modifier.weight(1f))
                Checkbox(checked = stopProcessing, onCheckedChange = { stopProcessing = it })
            }

            NythePrimaryButton(
                text = if (initialRule == null || duplicateMode) "Create Rule" else "Save Changes",
                enabled = isValid,
                onClick = {
                    val normConds = conditions.map { c ->
                        val isBool = NytheRuleCatalog.booleanConditionTypes.contains(c.type)
                        UiRuleCondition(c.type, if (isBool) "" else c.match.ifEmpty { "contains" }, if (isBool) emptyList() else c.values)
                    }
                    val normActs = actions.map { a ->
                        val needsVal = NytheRuleCatalog.textValueActions.contains(a.type) || a.type == "forward_to"
                        UiRuleAction(a.type, if (needsVal) a.value.trim() else "")
                    }.toMutableList()
                    if (stopProcessing && normActs.none { it.type == "stop" }) normActs.add(UiRuleAction("stop", ""))
                    onSave(if (duplicateMode) null else initialRule?.id, name.trim(), operator, forwards, replies, sends, normConds, normActs, initialRule?.active ?: true)
                },
                modifier = Modifier.fillMaxWidth(),
                height = 48.dp
            )
        }
    }

    pickCondIdx?.let { idx ->
        NytheOptionPickerDialog("Select Condition (IF)", "Choose which email field to inspect.", NytheRuleCatalog.conditionTypes, conditions[idx].type, onSelect = { sel ->
            val isBool = NytheRuleCatalog.booleanConditionTypes.contains(sel)
            conditions = conditions.toMutableList().also { it[idx] = UiRuleCondition(sel, if (isBool) "" else "contains", emptyList()) }
            pickCondIdx = null
        }, onDismiss = { pickCondIdx = null })
    }
    pickMatchIdx?.let { idx ->
        NytheOptionPickerDialog("Select Match Type", "Choose how the value should be matched.", NytheRuleCatalog.matchTypes, conditions[idx].match.ifEmpty { "contains" }, onSelect = { sel ->
            conditions = conditions.toMutableList().also { it[idx] = conditions[idx].copy(matchType = sel) }
            pickMatchIdx = null
        }, onDismiss = { pickMatchIdx = null })
    }
    pickActionIdx?.let { idx ->
        NytheOptionPickerDialog("Select Action (THEN)", "Choose the action to execute.", NytheRuleCatalog.actionTypes, actions[idx].type, onSelect = { sel ->
            actions = actions.toMutableList().also { it[idx] = UiRuleAction(sel, "") }
            pickActionIdx = null
        }, onDismiss = { pickActionIdx = null })
    }
}
