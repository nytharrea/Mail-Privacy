@file:Suppress("OPT_IN_IS_NOT_ENABLED", "EXPERIMENTAL_IS_NOT_ENABLED", "UNNECESSARY_OPT_IN")

package net.mailx.android.ui.screens

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import net.mailx.android.core.uniffi.OverviewSnapshot
import net.mailx.android.core.uniffi.SecurityPostureCheckRecord
import net.mailx.android.core.uniffi.SecurityPostureRecord
import net.mailx.android.core.uniffi.SubscriptionBanner
import net.mailx.android.core.uniffi.uniffiFormatGroupedInt
import net.mailx.android.ui.components.*
import net.mailx.android.ui.model.MainNavTab
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.LocalReducedMotion
import net.mailx.android.ui.theme.MailxIcons

private fun fmtCount(n: Long): String = uniffiFormatGroupedInt(n)

/**
 * Redesigned Privacy & Relay Command Center Overview.
 *
 * Designed as the analytical companion to the Aliases start screen:
 * 1. Privacy Shield Posture hero with animated circular score ring and actionable 6-point checklist
 * 2. Adaptive Relay Traffic Pulse (7D / 90D) with clean quiet-week representation
 * 3. 2x2 Interactive Alias Fleet matrix (Active, Pinned, Wildcard, Inactive)
 * 4. Quick Create strip + 2x2 Command Tools deck (Trackers, Reverse Send, Recipients & DNS, Rules)
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HomeDashboardTab(
    snapshot: OverviewSnapshot,
    securityPosture: SecurityPostureRecord,
    recipientsCount: Int = 0,
    customDomainsCount: Int = 0,
    rulesCount: Int = 0,
    blocklistCount: Int = 0,
    isLoading: Boolean = false,
    isQuickCreating: Boolean = false,
    defaultDomain: String,
    defaultFormat: String = "words",
    onRefresh: () -> Unit = {},
    onQuickCreateAlias: (onCreated: (String) -> Unit) -> Unit = {},
    onNavigateToFilter: (String) -> Unit,
    onNavigateToTab: (MainNavTab) -> Unit = {},
    onOpenTrackersReport: () -> Unit = {},
    onOpenReverseSend: () -> Unit = {},
    onOpenAccountSheet: () -> Unit = {},
    onOpenCreateAlias: () -> Unit,
    onRequestSwitchToWebSession: () -> Unit = {}
) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    val reducedMotion = LocalReducedMotion.current
    var chartMode by remember { mutableStateOf(RelayChartMode.CURVE) }
    var show90DayWindow by remember { mutableStateOf(false) }
    var selectedDayIdx by remember { mutableStateOf<Int?>(null) }
    var postureExpanded by remember { mutableStateOf(false) }
    var lastQuickCreated by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(lastQuickCreated) {
        if (lastQuickCreated != null) {
            delay(3200)
            lastQuickCreated = null
        }
    }

    PullToRefreshBox(isRefreshing = isLoading, onRefresh = onRefresh, modifier = Modifier.fillMaxSize()) {
        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 32.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            if (snapshot.subscriptionBanner !is SubscriptionBanner.None) {
                item(key = "sub_banner") {
                    SubscriptionStatusBanner(snapshot.subscriptionBanner, onOpenAccountSheet)
                }
            }

            // 1. HERO: Privacy Shield Posture Card
            item(key = "privacy_shield_hero") {
                PrivacyShieldHeroCard(
                    posture = securityPosture,
                    snapshot = snapshot,
                    defaultDomain = defaultDomain,
                    expanded = postureExpanded,
                    onToggleExpand = { postureExpanded = !postureExpanded },
                    onNavigateToFilter = onNavigateToFilter,
                    onCheckClick = { check ->
                        when (check.key) {
                            "totp", "passkey" -> if (snapshot.isWebSession) onOpenAccountSheet() else onRequestSwitchToWebSession()
                            "trackers", "header" -> onNavigateToTab(MainNavTab.SETTINGS)
                            "pgp", "domain" -> onNavigateToTab(MainNavTab.RECIPIENTS)
                        }
                    }
                )
            }

            // 2. RELAY TRAFFIC PULSE (Smart 7D / 90D Telemetry)
            item(key = "relay_traffic_pulse") {
                RelayTrafficPulseCard(
                    snapshot = snapshot,
                    chartMode = chartMode,
                    show90DayWindow = show90DayWindow,
                    selectedDayIdx = selectedDayIdx,
                    onSelectWindow = { is90d -> show90DayWindow = is90d; selectedDayIdx = null },
                    onSelectChartMode = { chartMode = it },
                    onSelectDay = { selectedDayIdx = it },
                    onRequestSwitchToWebSession = onRequestSwitchToWebSession
                )
            }

            // 3. ALIAS FLEET 2x2 MATRIX
            item(key = "fleet_header") {
                MailxSectionHeader(
                    title = "Alias Fleet",
                    countBadge = snapshot.totalAliases.toInt(),
                    actionText = "Manage all",
                    onActionClick = { onNavigateToFilter("active_inactive") }
                )
            }
            item(key = "fleet_grid") {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        FleetMetricTile(
                            label = "Active",
                            subtitle = "Receiving mail",
                            value = fmtCount(snapshot.activeAliases.toLong()),
                            icon = MailxIcons.AtSign,
                            accent = semantic.forwarded,
                            modifier = Modifier.weight(1f),
                            onClick = { onNavigateToFilter("active") }
                        )
                        FleetMetricTile(
                            label = "Pinned",
                            subtitle = "Quick access",
                            value = fmtCount(snapshot.pinnedAliases.toLong()),
                            icon = MailxIcons.Pin,
                            accent = semantic.paused,
                            modifier = Modifier.weight(1f),
                            onClick = { onNavigateToFilter("pinned_only") }
                        )
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        FleetMetricTile(
                            label = "Wildcard",
                            subtitle = "On-the-fly prefix",
                            value = fmtCount(snapshot.wildcardAliases.toLong()),
                            icon = MailxIcons.Wildcard,
                            accent = semantic.relay,
                            modifier = Modifier.weight(1f),
                            onClick = { onNavigateToFilter("wildcard_only") }
                        )
                        FleetMetricTile(
                            label = "Inactive",
                            subtitle = "Silenced & paused",
                            value = fmtCount(snapshot.inactiveAliases.toLong()),
                            icon = MailxIcons.Pause,
                            accent = scheme.onSurfaceVariant,
                            modifier = Modifier.weight(1f),
                            onClick = { onNavigateToFilter("inactive") }
                        )
                    }
                }
            }

            // 4. COMMAND TOOLS & QUICK CREATE
            item(key = "tools_header") {
                MailxSectionHeader(title = "Command Tools")
            }
            item(key = "quick_create_strip") {
                Surface(
                    shape = RoundedCornerShape(18.dp),
                    color = scheme.surfaceContainerLow,
                    modifier = Modifier
                        .fillMaxWidth()
                        .border(0.75.dp, scheme.outlineVariant.copy(alpha = 0.7f), RoundedCornerShape(18.dp))
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable(enabled = snapshot.canCreateAlias && !isQuickCreating) {
                                onQuickCreateAlias { lastQuickCreated = it }
                            }
                            .padding(horizontal = 14.dp, vertical = 13.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Surface(
                            shape = RoundedCornerShape(12.dp),
                            color = if (lastQuickCreated != null) semantic.forwardedContainer else scheme.primary,
                            modifier = Modifier.size(40.dp)
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                if (isQuickCreating) {
                                    CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp, color = scheme.onPrimary)
                                } else {
                                    AnimatedContent(
                                        targetState = lastQuickCreated != null,
                                        transitionSpec = {
                                            if (reducedMotion) fadeIn(snap()).togetherWith(fadeOut(snap()))
                                            else fadeIn(tween(140)).togetherWith(fadeOut(tween(110)))
                                        },
                                        label = "overview_qc_icon"
                                    ) { created ->
                                        Icon(
                                            if (created) MailxIcons.Check else MailxIcons.Add,
                                            contentDescription = "Quick create alias",
                                            tint = if (created) semantic.onForwardedContainer else scheme.onPrimary,
                                            modifier = Modifier.size(20.dp)
                                        )
                                    }
                                }
                            }
                        }
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = when {
                                    !snapshot.canCreateAlias -> "Alias creation paused"
                                    isQuickCreating -> "Creating alias..."
                                    lastQuickCreated != null -> "Copied to clipboard"
                                    else -> "Quick Create & Copy"
                                },
                                style = MaterialTheme.typography.titleSmall,
                                fontWeight = FontWeight.SemiBold,
                                color = scheme.onSurface,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            Text(
                                text = lastQuickCreated ?: "@$defaultDomain · ${defaultFormat.replaceFirstChar { it.uppercaseChar() }}",
                                fontSize = 12.sp,
                                fontFamily = FontFamily.Monospace,
                                color = if (lastQuickCreated != null) semantic.forwarded else scheme.onSurfaceVariant,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                        if (snapshot.canCreateAlias) {
                            Surface(
                                onClick = onOpenCreateAlias,
                                shape = RoundedCornerShape(10.dp),
                                color = scheme.surfaceContainerHigh
                            ) {
                                Text(
                                    text = "Custom",
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = scheme.onSurface,
                                    modifier = Modifier.padding(horizontal = 11.dp, vertical = 7.dp)
                                )
                            }
                        }
                    }
                }
            }
            item(key = "tools_grid") {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        CommandToolTile(
                            title = "Trackers Report",
                            subtitle = "Decode spy pixels",
                            icon = MailxIcons.ShieldCheck,
                            tint = semantic.forwarded,
                            modifier = Modifier.weight(1f),
                            onClick = onOpenTrackersReport
                        )
                        CommandToolTile(
                            title = "Reverse Send",
                            subtitle = "Reply from alias",
                            icon = MailxIcons.Send,
                            tint = semantic.relay,
                            modifier = Modifier.weight(1f),
                            onClick = onOpenReverseSend
                        )
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        CommandToolTile(
                            title = "Recipients & DNS",
                            subtitle = if (snapshot.isWebSession) "$recipientsCount inbox · $customDomainsCount domains" else "Requires Web Session",
                            icon = MailxIcons.Inbox,
                            tint = semantic.paused,
                            locked = !snapshot.isWebSession,
                            modifier = Modifier.weight(1f),
                            onClick = { onNavigateToTab(MainNavTab.RECIPIENTS) }
                        )
                        CommandToolTile(
                            title = "Rules & Blocklist",
                            subtitle = if (snapshot.isWebSession) "$rulesCount rules · $blocklistCount blocked" else "Requires Web Session",
                            icon = MailxIcons.SlidersHorizontal,
                            tint = scheme.secondary,
                            locked = !snapshot.isWebSession,
                            modifier = Modifier.weight(1f),
                            onClick = { onNavigateToTab(MainNavTab.RULES) }
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun PrivacyShieldHeroCard(
    posture: SecurityPostureRecord,
    snapshot: OverviewSnapshot,
    defaultDomain: String,
    expanded: Boolean,
    onToggleExpand: () -> Unit,
    onNavigateToFilter: (String) -> Unit,
    onCheckClick: (SecurityPostureCheckRecord) -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    val reducedMotion = LocalReducedMotion.current
    val scoreInt = posture.scorePct.toInt().coerceIn(0, 100)
    val gaugeAccent = when {
        scoreInt >= 80 -> semantic.forwarded
        scoreInt >= 50 -> semantic.relay
        else -> semantic.paused
    }
    val gaugeContainer = when {
        scoreInt >= 80 -> semantic.forwardedContainer
        scoreInt >= 50 -> semantic.relayContainer
        else -> semantic.pausedContainer
    }
    val gaugeOnContainer = when {
        scoreInt >= 80 -> semantic.onForwardedContainer
        scoreInt >= 50 -> semantic.onRelayContainer
        else -> semantic.onPausedContainer
    }
    val animatedSweep by animateFloatAsState(
        targetValue = (scoreInt / 100f).coerceIn(0.04f, 1f),
        animationSpec = if (reducedMotion) snap() else tween(520, easing = CubicBezierEasing(0.05f, 0.7f, 0.1f, 1f)),
        label = "posture_sweep"
    )

    Surface(
        shape = RoundedCornerShape(20.dp),
        color = scheme.surfaceContainerLow,
        modifier = Modifier
            .fillMaxWidth()
            .border(0.75.dp, scheme.outlineVariant.copy(alpha = 0.75f), RoundedCornerShape(20.dp))
    ) {
        Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth().clickable(onClick = onToggleExpand),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                Box(Modifier.size(72.dp), contentAlignment = Alignment.Center) {
                    val trackColor = scheme.surfaceContainerHighest
                    Canvas(Modifier.fillMaxSize()) {
                        val stroke = 7.dp.toPx()
                        val inset = stroke / 2f
                        val arcSize = Size(size.width - stroke, size.height - stroke)
                        drawArc(
                            color = trackColor,
                            startAngle = -90f,
                            sweepAngle = 360f,
                            useCenter = false,
                            topLeft = Offset(inset, inset),
                            size = arcSize,
                            style = Stroke(width = stroke, cap = StrokeCap.Round)
                        )
                        drawArc(
                            color = gaugeAccent,
                            startAngle = -90f,
                            sweepAngle = 360f * animatedSweep,
                            useCenter = false,
                            topLeft = Offset(inset, inset),
                            size = arcSize,
                            style = Stroke(width = stroke, cap = StrokeCap.Round)
                        )
                    }
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Text(
                            text = "$scoreInt%",
                            fontSize = 17.sp,
                            fontFamily = FontFamily.Monospace,
                            fontWeight = FontWeight.Bold,
                            color = scheme.onSurface
                        )
                    }
                }

                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(
                            text = "Privacy Shield",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.SemiBold,
                            color = scheme.onSurface
                        )
                        Surface(shape = RoundedCornerShape(999.dp), color = gaugeContainer) {
                            Text(
                                text = posture.headline.ifBlank { "Baseline" },
                                fontSize = 11.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = gaugeOnContainer,
                                modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                            )
                        }
                    }
                    Text(
                        text = "${posture.passedCount} of ${posture.totalCount} protections active · @$defaultDomain",
                        style = MaterialTheme.typography.bodySmall,
                        color = scheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text(
                            text = if (expanded) "Hide checklist" else "Inspect protections",
                            style = MaterialTheme.typography.labelMedium,
                            fontWeight = FontWeight.SemiBold,
                            color = scheme.primary
                        )
                        Icon(
                            if (expanded) MailxIcons.ChevronUp else MailxIcons.ChevronDown,
                            contentDescription = null,
                            tint = scheme.primary,
                            modifier = Modifier.size(14.dp)
                        )
                        if (!snapshot.isWebSession) {
                            Spacer(Modifier.width(4.dp))
                            MailxPillBadge("Lite", scheme.surfaceContainerHigh, scheme.onSurfaceVariant)
                        }
                    }
                }
            }

            // Compact 3-chip active protection summary when collapsed
            if (!expanded) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    PostureMiniChip("Trackers", snapshot.trackersBlocked, Modifier.weight(1f))
                    PostureMiniChip("OpenPGP", snapshot.pgpActive, Modifier.weight(1f))
                    PostureMiniChip("No Banner", snapshot.headerStripped, Modifier.weight(1f))
                }
            }

            // Expandable 6-point Rust security posture checklist
            AnimatedVisibility(
                visible = expanded,
                enter = fadeIn(tween(150)) + expandVertically(),
                exit = fadeOut(tween(110)) + shrinkVertically()
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    HorizontalDivider(thickness = 0.75.dp, color = scheme.outlineVariant.copy(alpha = 0.6f))
                    Spacer(Modifier.height(2.dp))
                    posture.checks.chunked(2).forEach { pair ->
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            pair.forEach { check ->
                                Surface(
                                    onClick = { onCheckClick(check) },
                                    shape = RoundedCornerShape(12.dp),
                                    color = if (check.passed) semantic.forwardedContainer.copy(alpha = 0.45f) else scheme.surfaceContainerHigh,
                                    modifier = Modifier.weight(1f)
                                ) {
                                    Row(
                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 9.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(7.dp)
                                    ) {
                                        Box(
                                            modifier = Modifier
                                                .size(16.dp)
                                                .clip(CircleShape)
                                                .background(if (check.passed) semantic.forwarded else scheme.outlineVariant),
                                            contentAlignment = Alignment.Center
                                        ) {
                                            if (check.passed) {
                                                Icon(MailxIcons.Check, null, tint = scheme.surface, modifier = Modifier.size(11.dp))
                                            }
                                        }
                                        Text(
                                            text = check.label,
                                            fontSize = 12.sp,
                                            fontWeight = if (check.passed) FontWeight.SemiBold else FontWeight.Medium,
                                            color = if (check.passed) scheme.onSurface else scheme.onSurfaceVariant,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis
                                        )
                                    }
                                }
                            }
                            if (pair.size == 1) Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }

            if (snapshot.highSpamAliases > 0u || snapshot.brokenDomainAliases > 0u) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (snapshot.highSpamAliases > 0u) {
                        Surface(
                            onClick = { onNavigateToFilter("high_spam") },
                            shape = RoundedCornerShape(10.dp),
                            color = scheme.errorContainer
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(5.dp)
                            ) {
                                Icon(MailxIcons.Alert, null, tint = scheme.onErrorContainer, modifier = Modifier.size(13.dp))
                                Text("${snapshot.highSpamAliases} high spam", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onErrorContainer)
                            }
                        }
                    }
                    if (snapshot.brokenDomainAliases > 0u) {
                        Surface(
                            onClick = { onNavigateToFilter("broken_domain") },
                            shape = RoundedCornerShape(10.dp),
                            color = semantic.pausedContainer
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(5.dp)
                            ) {
                                Icon(MailxIcons.Alert, null, tint = semantic.onPausedContainer, modifier = Modifier.size(13.dp))
                                Text("${snapshot.brokenDomainAliases} DNS issue", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = semantic.onPausedContainer)
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun PostureMiniChip(label: String, active: Boolean, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    Surface(
        shape = RoundedCornerShape(10.dp),
        color = if (active) semantic.forwardedContainer.copy(alpha = 0.4f) else scheme.surfaceContainerHigh.copy(alpha = 0.7f),
        modifier = modifier
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Box(
                Modifier
                    .size(7.dp)
                    .clip(CircleShape)
                    .background(if (active) semantic.forwarded else scheme.outlineVariant)
            )
            Text(
                text = label,
                fontSize = 12.sp,
                fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
                color = if (active) scheme.onSurface else scheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@Composable
private fun RelayTrafficPulseCard(
    snapshot: OverviewSnapshot,
    chartMode: RelayChartMode,
    show90DayWindow: Boolean,
    selectedDayIdx: Int?,
    onSelectWindow: (Boolean) -> Unit,
    onSelectChartMode: (RelayChartMode) -> Unit,
    onSelectDay: (Int?) -> Unit,
    onRequestSwitchToWebSession: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    val activePt = selectedDayIdx?.let { snapshot.dailyPoints.getOrNull(it) }
    val headlineTotal = if (show90DayWindow || !snapshot.isWebSession) snapshot.totalEvents90d else snapshot.weekTotalEvents
    val windowLabel = when {
        !snapshot.isWebSession -> "cached total events"
        activePt != null -> "${activePt.dateIso} · ${activePt.forwards} fwd · ${activePt.blocks} blk"
        show90DayWindow -> "events in 90 days"
        else -> "events in 7 days"
    }

    Surface(
        shape = RoundedCornerShape(20.dp),
        color = scheme.surfaceContainerLow,
        modifier = Modifier
            .fillMaxWidth()
            .border(0.75.dp, scheme.outlineVariant.copy(alpha = 0.75f), RoundedCornerShape(20.dp))
    ) {
        Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.Top) {
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text("Relay Traffic", style = MaterialTheme.typography.labelLarge, color = scheme.onSurfaceVariant)
                    Row(verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(
                            text = fmtCount(headlineTotal.toLong()),
                            fontSize = 26.sp,
                            fontFamily = FontFamily.Monospace,
                            fontWeight = FontWeight.Bold,
                            color = scheme.onSurface
                        )
                        Text(
                            text = windowLabel,
                            style = MaterialTheme.typography.bodySmall,
                            color = scheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.padding(bottom = 4.dp)
                        )
                    }
                }
                if (snapshot.isWebSession) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                        Surface(shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh) {
                            Row(Modifier.padding(2.dp)) {
                                WindowChip("7D", !show90DayWindow) { onSelectWindow(false) }
                                WindowChip("90D", show90DayWindow) { onSelectWindow(true) }
                            }
                        }
                        if (!show90DayWindow && snapshot.weekTotalEvents > 0u) {
                            Surface(shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh) {
                                Row(Modifier.padding(2.dp)) {
                                    ChartModeToggleIcon(chartMode == RelayChartMode.CURVE, MailxIcons.ChartCurve, "Curve chart") { onSelectChartMode(RelayChartMode.CURVE) }
                                    ChartModeToggleIcon(chartMode == RelayChartMode.BARS, MailxIcons.ChartBars, "Bar chart") { onSelectChartMode(RelayChartMode.BARS) }
                                }
                            }
                        }
                    }
                }
            }

            // Crisp 3-column metrics strip
            val fwdVal = if (show90DayWindow || !snapshot.isWebSession) snapshot.forwards90d else snapshot.weekForwards
            val blkVal = if (show90DayWindow || !snapshot.isWebSession) snapshot.blocks90d else snapshot.weekBlocks
            val outVal = if (show90DayWindow || !snapshot.isWebSession) (snapshot.replies90d + snapshot.sends90d) else (snapshot.weekReplies + snapshot.weekSends)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                TrafficMetricBadge("Forwarded", fmtCount(fwdVal.toLong()), if (show90DayWindow || !snapshot.isWebSession) "${snapshot.deliveredRatePct}%" else null, semantic.forwarded, Modifier.weight(1f))
                TrafficMetricBadge("Blocked", fmtCount(blkVal.toLong()), if (show90DayWindow || !snapshot.isWebSession) "${snapshot.blockedRatePct}%" else null, scheme.error, Modifier.weight(1f))
                TrafficMetricBadge("Outbound", fmtCount(outVal.toLong()), if (show90DayWindow || !snapshot.isWebSession) "${snapshot.outboundRatePct}%" else null, semantic.relay, Modifier.weight(1f))
            }

            when {
                !snapshot.isWebSession -> {
                    MailxTelemetryBar(snapshot.forwards90d.toInt(), snapshot.replies90d.toInt(), snapshot.sends90d.toInt(), snapshot.blocks90d.toInt())
                    TextButton(onClick = onRequestSwitchToWebSession, contentPadding = PaddingValues(0.dp)) {
                        Text("Sign in with Email or Passkey for live 7-day charts", style = MaterialTheme.typography.labelMedium, color = scheme.primary)
                    }
                }
                show90DayWindow -> {
                    MailxTelemetryBar(snapshot.forwards90d.toInt(), snapshot.replies90d.toInt(), snapshot.sends90d.toInt(), snapshot.blocks90d.toInt())
                }
                snapshot.weekTotalEvents == 0uL -> {
                    // Clean, compact quiet-week strip instead of a huge blank flat-line box
                    Surface(
                        shape = RoundedCornerShape(12.dp),
                        color = scheme.surfaceContainerHigh.copy(alpha = 0.55f),
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Column(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 11.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                    Box(Modifier.size(7.dp).clip(CircleShape).background(semantic.forwarded))
                                    Text("Quiet 7-day window", style = MaterialTheme.typography.labelMedium, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                                }
                                Text("Live relay active", fontSize = 11.sp, color = scheme.onSurfaceVariant)
                            }
                            if (snapshot.dailyPoints.isNotEmpty()) {
                                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                                    snapshot.dailyPoints.forEach { pt ->
                                        Column(
                                            modifier = Modifier.weight(1f),
                                            horizontalAlignment = Alignment.CenterHorizontally,
                                            verticalArrangement = Arrangement.spacedBy(4.dp)
                                        ) {
                                            Box(
                                                Modifier
                                                    .fillMaxWidth()
                                                    .height(4.dp)
                                                    .clip(RoundedCornerShape(999.dp))
                                                    .background(scheme.outlineVariant.copy(alpha = 0.6f))
                                            )
                                            Text(
                                                text = pt.label,
                                                fontSize = 10.sp,
                                                fontFamily = FontFamily.Monospace,
                                                color = scheme.onSurfaceVariant,
                                                maxLines = 1,
                                                textAlign = TextAlign.Center
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                else -> {
                    RelayAnalyticsChart(snapshot.dailyPoints, chartMode, selectedDayIdx, onSelectDay)
                }
            }
        }
    }
}

@Composable
private fun WindowChip(label: String, selected: Boolean, onClick: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(8.dp),
        color = if (selected) scheme.primary else Color.Transparent
    ) {
        Text(
            text = label,
            fontSize = 11.sp,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.SemiBold,
            color = if (selected) scheme.onPrimary else scheme.onSurfaceVariant,
            modifier = Modifier.padding(horizontal = 9.dp, vertical = 6.dp)
        )
    }
}

@Composable
private fun TrafficMetricBadge(
    label: String,
    value: String,
    pct: String?,
    dotColor: Color,
    modifier: Modifier = Modifier
) {
    val scheme = MaterialTheme.colorScheme
    Surface(
        shape = RoundedCornerShape(12.dp),
        color = scheme.surfaceContainerHigh.copy(alpha = 0.55f),
        modifier = modifier
    ) {
        Column(Modifier.padding(horizontal = 10.dp, vertical = 9.dp), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                Box(Modifier.size(6.dp).clip(CircleShape).background(dotColor))
                Text(label, fontSize = 11.sp, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            Row(verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(value, fontSize = 15.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.onSurface)
                if (pct != null) {
                    Text(pct, fontSize = 11.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant)
                }
            }
        }
    }
}

@Composable
private fun FleetMetricTile(
    label: String,
    subtitle: String,
    value: String,
    icon: ImageVector,
    accent: Color,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(16.dp),
        color = scheme.surfaceContainerLow,
        modifier = modifier.border(0.75.dp, scheme.outlineVariant.copy(alpha = 0.65f), RoundedCornerShape(16.dp))
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(32.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(accent.copy(alpha = 0.14f)),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(icon, contentDescription = null, tint = accent, modifier = Modifier.size(16.dp))
                }
                Text(
                    text = value,
                    fontSize = 20.sp,
                    fontFamily = FontFamily.Monospace,
                    fontWeight = FontWeight.Bold,
                    color = scheme.onSurface
                )
            }
            Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
                Text(label, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(subtitle, fontSize = 11.5.sp, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}

@Composable
private fun CommandToolTile(
    title: String,
    subtitle: String,
    icon: ImageVector,
    tint: Color,
    locked: Boolean = false,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(16.dp),
        color = scheme.surfaceContainerLow,
        modifier = modifier.border(0.75.dp, scheme.outlineVariant.copy(alpha = 0.65f), RoundedCornerShape(16.dp))
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(32.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(if (locked) scheme.surfaceContainerHigh else tint.copy(alpha = 0.14f)),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(icon, contentDescription = null, tint = if (locked) scheme.onSurfaceVariant else tint, modifier = Modifier.size(16.dp))
                }
                Icon(
                    if (locked) MailxIcons.Lock else MailxIcons.ChevronRight,
                    contentDescription = null,
                    tint = scheme.onSurfaceVariant,
                    modifier = Modifier.size(15.dp)
                )
            }
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(title, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(subtitle, fontSize = 11.5.sp, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}

@Composable
private fun SubscriptionStatusBanner(banner: SubscriptionBanner, onOpenAccount: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    val (bg, fg, title, subtitle) = when (banner) {
        is SubscriptionBanner.GracePeriod -> Quad(semantic.pausedContainer, semantic.onPausedContainer, "Subscription in grace period", "Renew soon to keep creating new aliases.")
        is SubscriptionBanner.LimitedAccess -> Quad(scheme.errorContainer, scheme.onErrorContainer, "Limited access mode", "New alias creation is disabled until subscription is renewed.")
        is SubscriptionBanner.PendingDelete -> Quad(scheme.errorContainer, scheme.onErrorContainer, "Account scheduled for deletion", "Subscription was terminated. Review account status.")
        is SubscriptionBanner.Outage -> Quad(semantic.pausedContainer, semantic.onPausedContainer, "Subscription sync delayed", "Billing verification is temporarily delayed; service remains active.")
        SubscriptionBanner.None -> return
    }
    Surface(onClick = onOpenAccount, shape = RoundedCornerShape(16.dp), color = bg, modifier = Modifier.fillMaxWidth()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Icon(MailxIcons.Alert, null, tint = fg, modifier = Modifier.size(18.dp))
            Column(Modifier.weight(1f)) {
                Text(title, style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold, color = fg)
                Text(subtitle, style = MaterialTheme.typography.bodySmall, color = fg.copy(alpha = 0.88f))
            }
            Icon(MailxIcons.ChevronRight, null, tint = fg, modifier = Modifier.size(16.dp))
        }
    }
}

private data class Quad<A, B, C, D>(val first: A, val second: B, val third: C, val fourth: D)

@Composable
private fun ChartModeToggleIcon(selected: Boolean, icon: ImageVector, contentDescription: String, onClick: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    Surface(onClick = onClick, shape = RoundedCornerShape(8.dp), color = if (selected) scheme.primary else Color.Transparent, modifier = Modifier.size(30.dp)) {
        Box(contentAlignment = Alignment.Center) {
            Icon(icon, contentDescription, tint = if (selected) scheme.onPrimary else scheme.onSurfaceVariant, modifier = Modifier.size(15.dp))
        }
    }
}
