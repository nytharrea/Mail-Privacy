@file:Suppress("OPT_IN_IS_NOT_ENABLED", "EXPERIMENTAL_IS_NOT_ENABLED", "UNNECESSARY_OPT_IN")

package dev.nythe.app.ui.screens

import androidx.compose.animation.*
import androidx.compose.animation.core.*
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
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
import dev.nythe.app.core.uniffi.*
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.MainNavTab
import dev.nythe.app.ui.theme.LocalNytheSemanticColors
import dev.nythe.app.ui.theme.LocalReducedMotion
import dev.nythe.app.ui.theme.NytheIcons
import kotlinx.coroutines.delay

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
    val semantic = LocalNytheSemanticColors.current
    val reducedMotion = LocalReducedMotion.current
    var chartMode by remember { mutableStateOf(RelayChartMode.CURVE) }
    var show90d by remember { mutableStateOf(false) }
    var selectedDayIdx by remember { mutableStateOf<Int?>(null) }
    var postureExpanded by remember { mutableStateOf(false) }
    var lastQuickCreated by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(lastQuickCreated) {
        if (lastQuickCreated != null) { delay(3200); lastQuickCreated = null }
    }

    val view = remember(snapshot, securityPosture, defaultDomain, defaultFormat, recipientsCount, customDomainsCount, rulesCount, blocklistCount, show90d, selectedDayIdx) {
        uniffiPresentOverviewView(
            snapshot, securityPosture, defaultDomain, defaultFormat,
            recipientsCount.toUInt(), customDomainsCount.toUInt(), rulesCount.toUInt(), blocklistCount.toUInt(),
            show90d, selectedDayIdx
        )
    }
    val qc = remember(snapshot.canCreateAlias, isQuickCreating, lastQuickCreated, view.quickCreateSubtitle) {
        uniffiPresentQuickCreateCard(snapshot.canCreateAlias, isQuickCreating, lastQuickCreated, view.quickCreateSubtitle)
    }

    PullToRefreshBox(isRefreshing = isLoading, onRefresh = onRefresh, modifier = Modifier.fillMaxSize()) {
        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 32.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            if (view.banner.visible) {
                item(key = "sub_banner") {
                    val (bg, fg) = resolveSchemaToneContainerPair(view.banner.tone)
                    Surface(onClick = onOpenAccountSheet, shape = RoundedCornerShape(16.dp), color = bg, modifier = Modifier.fillMaxWidth()) {
                        Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            Icon(NytheIcons.Alert, null, tint = fg, modifier = Modifier.size(18.dp))
                            Column(Modifier.weight(1f)) {
                                Text(view.banner.title, style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold, color = fg)
                                Text(view.banner.subtitle, style = MaterialTheme.typography.bodySmall, color = fg.copy(alpha = 0.88f))
                            }
                            Icon(NytheIcons.ChevronRight, null, tint = fg, modifier = Modifier.size(16.dp))
                        }
                    }
                }
            }

            item(key = "privacy_shield_hero") {
                PrivacyShieldHeroCard(
                    view = view, snapshot = snapshot, expanded = postureExpanded,
                    onToggleExpand = { postureExpanded = !postureExpanded },
                    onNavigateToFilter = onNavigateToFilter,
                    onCheckAction = { route ->
                        when (route) {
                            "account" -> onOpenAccountSheet()
                            "switch_web" -> onRequestSwitchToWebSession()
                            "recipients" -> onNavigateToTab(MainNavTab.RECIPIENTS)
                            else -> onNavigateToTab(MainNavTab.SETTINGS)
                        }
                    }
                )
            }

            item(key = "relay_traffic_pulse") {
                RelayTrafficPulseCard(
                    view = view, snapshot = snapshot, chartMode = chartMode, show90d = show90d, selectedDayIdx = selectedDayIdx,
                    onSelectWindow = { show90d = it; selectedDayIdx = null },
                    onSelectChartMode = { chartMode = it },
                    onSelectDay = { selectedDayIdx = it },
                    onRequestSwitchToWebSession = onRequestSwitchToWebSession
                )
            }

            item(key = "fleet_header") {
                NytheSectionHeader("Alias Fleet", countBadge = snapshot.totalAliases.toInt(), actionText = "Manage all") { onNavigateToFilter("active_inactive") }
            }
            item(key = "fleet_grid") {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    view.fleetTiles.chunked(2).forEach { rowTiles ->
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            rowTiles.forEach { tile ->
                                OverviewTileCard(tile.title, tile.subtitle, tile.value, NytheIcons.byKey(tile.iconKey), resolveSchemaToneColor(tile.tone), false, Modifier.weight(1f)) { onNavigateToFilter(tile.key) }
                            }
                        }
                    }
                }
            }

            item(key = "tools_header") { NytheSectionHeader("Command Tools") }
            item(key = "quick_create_strip") {
                NytheCard(radius = 18.dp, containerColor = scheme.surfaceContainerLow, borderColor = scheme.outlineVariant.copy(alpha = 0.7f), contentPadding = PaddingValues(0.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth()
                            .clickable(enabled = snapshot.canCreateAlias && !isQuickCreating) { onQuickCreateAlias { lastQuickCreated = it } }
                            .padding(horizontal = 14.dp, vertical = 13.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Surface(shape = RoundedCornerShape(12.dp), color = if (qc.showCreatedCheck) semantic.forwardedContainer else scheme.primary, modifier = Modifier.size(40.dp)) {
                            Box(contentAlignment = Alignment.Center) {
                                if (isQuickCreating) {
                                    CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp, color = scheme.onPrimary)
                                } else {
                                    AnimatedContent(qc.showCreatedCheck, transitionSpec = { if (reducedMotion) fadeIn(snap()).togetherWith(fadeOut(snap())) else fadeIn(tween(140)).togetherWith(fadeOut(tween(110))) }, label = "qc_ic") { created ->
                                        Icon(if (created) NytheIcons.Check else NytheIcons.Add, "Quick create alias", tint = if (created) semantic.onForwardedContainer else scheme.onPrimary, modifier = Modifier.size(20.dp))
                                    }
                                }
                            }
                        }
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(qc.headline, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(qc.subtitle, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = if (qc.showCreatedCheck) semantic.forwarded else scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                        if (snapshot.canCreateAlias) {
                            Surface(onClick = onOpenCreateAlias, shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh) {
                                Text("Custom", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, modifier = Modifier.padding(horizontal = 11.dp, vertical = 7.dp))
                            }
                        }
                    }
                }
            }
            item(key = "tools_grid") {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    view.commandTiles.chunked(2).forEach { rowTiles ->
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            rowTiles.forEach { tile ->
                                OverviewTileCard(tile.title, tile.subtitle, "", NytheIcons.byKey(tile.iconKey), resolveSchemaToneColor(tile.tone), tile.locked, Modifier.weight(1f)) {
                                    when (tile.key) {
                                        "trackers" -> onOpenTrackersReport()
                                        "reverse_send" -> onOpenReverseSend()
                                        "recipients" -> onNavigateToTab(MainNavTab.RECIPIENTS)
                                        "rules" -> onNavigateToTab(MainNavTab.RULES)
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
private fun PrivacyShieldHeroCard(
    view: OverviewPresentationRecord,
    snapshot: OverviewSnapshot,
    expanded: Boolean,
    onToggleExpand: () -> Unit,
    onNavigateToFilter: (String) -> Unit,
    onCheckAction: (String) -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalNytheSemanticColors.current
    val reducedMotion = LocalReducedMotion.current
    val gaugeAccent = resolveSchemaToneColor(view.postureTone)
    val (gaugeContainer, gaugeOnContainer) = resolveSchemaToneContainerPair(view.postureTone)
    val animatedSweep by animateFloatAsState(
        targetValue = view.postureSweep,
        animationSpec = if (reducedMotion) snap() else tween(520, easing = CubicBezierEasing(0.05f, 0.7f, 0.1f, 1f)),
        label = "posture_sweep"
    )

    NytheCard(radius = 20.dp, containerColor = scheme.surfaceContainerLow, borderColor = scheme.outlineVariant.copy(alpha = 0.75f), contentPadding = PaddingValues(16.dp), spacing = 14.dp) {
        Row(Modifier.fillMaxWidth().clickable(onClick = onToggleExpand), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            Box(Modifier.size(72.dp), contentAlignment = Alignment.Center) {
                Canvas(Modifier.fillMaxSize()) {
                    val stroke = 7.dp.toPx(); val inset = stroke / 2f; val arcSize = Size(size.width - stroke, size.height - stroke)
                    drawArc(scheme.surfaceContainerHighest, -90f, 360f, false, Offset(inset, inset), arcSize, style = Stroke(stroke, cap = StrokeCap.Round))
                    drawArc(gaugeAccent, -90f, 360f * animatedSweep, false, Offset(inset, inset), arcSize, style = Stroke(stroke, cap = StrokeCap.Round))
                }
                Text("${view.postureScore}%", fontSize = 17.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.onSurface)
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("Privacy Shield", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                    Surface(shape = RoundedCornerShape(999.dp), color = gaugeContainer) {
                        Text(view.postureHeadline, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = gaugeOnContainer, modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp))
                    }
                }
                Text(view.postureSubtitle, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(if (expanded) "Hide checklist" else "Inspect protections", style = MaterialTheme.typography.labelMedium, fontWeight = FontWeight.SemiBold, color = scheme.primary)
                    Icon(if (expanded) NytheIcons.ChevronUp else NytheIcons.ChevronDown, null, tint = scheme.primary, modifier = Modifier.size(14.dp))
                    if (!snapshot.isWebSession) { Spacer(Modifier.width(4.dp)); NythePillBadge("Lite", scheme.surfaceContainerHigh, scheme.onSurfaceVariant) }
                }
            }
        }

        if (!expanded) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                PostureMiniChip("Trackers", snapshot.trackersBlocked, Modifier.weight(1f))
                PostureMiniChip("OpenPGP", snapshot.pgpActive, Modifier.weight(1f))
                PostureMiniChip("No Banner", snapshot.headerStripped, Modifier.weight(1f))
            }
        }

        AnimatedVisibility(visible = expanded, enter = fadeIn(tween(150)) + expandVertically(), exit = fadeOut(tween(110)) + shrinkVertically()) {
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                HorizontalDivider(thickness = 0.75.dp, color = scheme.outlineVariant.copy(alpha = 0.6f))
                Spacer(Modifier.height(2.dp))
                view.postureChecks.chunked(2).forEach { pair ->
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        pair.forEach { check ->
                            Surface(onClick = { onCheckAction(check.routeAction) }, shape = RoundedCornerShape(12.dp), color = if (check.passed) semantic.forwardedContainer.copy(alpha = 0.45f) else scheme.surfaceContainerHigh, modifier = Modifier.weight(1f)) {
                                Row(Modifier.padding(horizontal = 10.dp, vertical = 9.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(7.dp)) {
                                    Box(Modifier.size(16.dp).clip(CircleShape).background(if (check.passed) semantic.forwarded else scheme.outlineVariant), contentAlignment = Alignment.Center) {
                                        if (check.passed) Icon(NytheIcons.Check, null, tint = scheme.surface, modifier = Modifier.size(11.dp))
                                    }
                                    Text(check.label, fontSize = 12.sp, fontWeight = if (check.passed) FontWeight.SemiBold else FontWeight.Medium, color = if (check.passed) scheme.onSurface else scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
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
                if (snapshot.highSpamAliases > 0u) AlertFilterChip("${snapshot.highSpamAliases} high spam", scheme.errorContainer, scheme.onErrorContainer) { onNavigateToFilter("high_spam") }
                if (snapshot.brokenDomainAliases > 0u) AlertFilterChip("${snapshot.brokenDomainAliases} DNS issue", semantic.pausedContainer, semantic.onPausedContainer) { onNavigateToFilter("broken_domain") }
            }
        }
    }
}

@Composable
private fun AlertFilterChip(label: String, bg: Color, fg: Color, onClick: () -> Unit) {
    Surface(onClick = onClick, shape = RoundedCornerShape(10.dp), color = bg) {
        Row(Modifier.padding(horizontal = 10.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
            Icon(NytheIcons.Alert, null, tint = fg, modifier = Modifier.size(13.dp))
            Text(label, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = fg)
        }
    }
}

@Composable
private fun PostureMiniChip(label: String, active: Boolean, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme; val semantic = LocalNytheSemanticColors.current
    Surface(shape = RoundedCornerShape(10.dp), color = if (active) semantic.forwardedContainer.copy(alpha = 0.4f) else scheme.surfaceContainerHigh.copy(alpha = 0.7f), modifier = modifier) {
        Row(Modifier.padding(horizontal = 10.dp, vertical = 7.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Box(Modifier.size(7.dp).clip(CircleShape).background(if (active) semantic.forwarded else scheme.outlineVariant))
            Text(label, fontSize = 12.sp, fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium, color = if (active) scheme.onSurface else scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

@Composable
private fun RelayTrafficPulseCard(
    view: OverviewPresentationRecord,
    snapshot: OverviewSnapshot,
    chartMode: RelayChartMode,
    show90d: Boolean,
    selectedDayIdx: Int?,
    onSelectWindow: (Boolean) -> Unit,
    onSelectChartMode: (RelayChartMode) -> Unit,
    onSelectDay: (Int?) -> Unit,
    onRequestSwitchToWebSession: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme; val semantic = LocalNytheSemanticColors.current
    NytheCard(radius = 20.dp, containerColor = scheme.surfaceContainerLow, borderColor = scheme.outlineVariant.copy(alpha = 0.75f), contentPadding = PaddingValues(16.dp), spacing = 12.dp) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.Top) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text("Relay Traffic", style = MaterialTheme.typography.labelLarge, color = scheme.onSurfaceVariant)
                Row(verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(view.trafficTotalFormatted, fontSize = 26.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.onSurface)
                    Text(view.trafficWindowLabel, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(bottom = 4.dp))
                }
            }
            if (snapshot.isWebSession) {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    Surface(shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh) {
                        Row(Modifier.padding(2.dp)) {
                            WindowChip("7D", !show90d) { onSelectWindow(false) }
                            WindowChip("90D", show90d) { onSelectWindow(true) }
                        }
                    }
                    if (!show90d && snapshot.weekTotalEvents > 0u) {
                        Surface(shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh) {
                            Row(Modifier.padding(2.dp)) {
                                ChartModeToggleIcon(chartMode == RelayChartMode.CURVE, NytheIcons.ChartCurve, "Curve chart") { onSelectChartMode(RelayChartMode.CURVE) }
                                ChartModeToggleIcon(chartMode == RelayChartMode.BARS, NytheIcons.ChartBars, "Bar chart") { onSelectChartMode(RelayChartMode.BARS) }
                            }
                        }
                    }
                }
            }
        }

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            view.trafficMetrics.forEach { metric ->
                val dot = resolveSchemaToneColor(metric.tone)
                Surface(shape = RoundedCornerShape(12.dp), color = scheme.surfaceContainerHigh.copy(alpha = 0.55f), modifier = Modifier.weight(1f)) {
                    Column(Modifier.padding(horizontal = 10.dp, vertical = 9.dp), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                            Box(Modifier.size(6.dp).clip(CircleShape).background(dot))
                            Text(metric.label, fontSize = 11.sp, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                        Row(verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(metric.value, fontSize = 15.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.onSurface)
                            metric.pctLabel?.let { Text(it, fontSize = 11.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant) }
                        }
                    }
                }
            }
        }

        when {
            !snapshot.isWebSession -> {
                NytheTelemetryBar(snapshot.forwards90d.toInt(), snapshot.replies90d.toInt(), snapshot.sends90d.toInt(), snapshot.blocks90d.toInt())
                TextButton(onClick = onRequestSwitchToWebSession, contentPadding = PaddingValues(0.dp)) {
                    Text("Sign in with Email or Passkey for live 7-day charts", style = MaterialTheme.typography.labelMedium, color = scheme.primary)
                }
            }
            show90d -> NytheTelemetryBar(snapshot.forwards90d.toInt(), snapshot.replies90d.toInt(), snapshot.sends90d.toInt(), snapshot.blocks90d.toInt())
            view.trafficIsQuietWeek -> {
                Surface(shape = RoundedCornerShape(12.dp), color = scheme.surfaceContainerHigh.copy(alpha = 0.55f), modifier = Modifier.fillMaxWidth()) {
                    Column(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 11.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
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
                                    Column(Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                        Box(Modifier.fillMaxWidth().height(4.dp).clip(RoundedCornerShape(999.dp)).background(scheme.outlineVariant.copy(alpha = 0.6f)))
                                        Text(pt.label, fontSize = 10.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant, maxLines = 1, textAlign = TextAlign.Center)
                                    }
                                }
                            }
                        }
                    }
                }
            }
            else -> RelayAnalyticsChart(snapshot.dailyPoints, chartMode, selectedDayIdx, onSelectDay)
        }
    }
}

@Composable
private fun WindowChip(label: String, selected: Boolean, onClick: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    Surface(onClick = onClick, shape = RoundedCornerShape(8.dp), color = if (selected) scheme.primary else Color.Transparent) {
        Text(label, fontSize = 11.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold, color = if (selected) scheme.onPrimary else scheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 9.dp, vertical = 6.dp))
    }
}

@Composable
private fun OverviewTileCard(
    title: String, subtitle: String, value: String, icon: ImageVector, accent: Color, locked: Boolean,
    modifier: Modifier = Modifier, onClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    NytheCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, borderColor = scheme.outlineVariant.copy(alpha = 0.65f), onClick = onClick, contentPadding = PaddingValues(14.dp), spacing = 10.dp, modifier = modifier) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            NytheIconBox(icon, if (locked) scheme.onSurfaceVariant else accent, if (locked) scheme.surfaceContainerHigh else accent.copy(alpha = 0.14f), 32.dp)
            if (value.isNotEmpty()) {
                Text(value, fontSize = 20.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.onSurface)
            } else {
                Icon(if (locked) NytheIcons.Lock else NytheIcons.ChevronRight, null, tint = scheme.onSurfaceVariant, modifier = Modifier.size(15.dp))
            }
        }
        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(subtitle, fontSize = 11.5.sp, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

@Composable
private fun ChartModeToggleIcon(selected: Boolean, icon: ImageVector, contentDescription: String, onClick: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    Surface(onClick = onClick, shape = RoundedCornerShape(8.dp), color = if (selected) scheme.primary else Color.Transparent, modifier = Modifier.size(30.dp)) {
        Box(contentAlignment = Alignment.Center) { Icon(icon, contentDescription, tint = if (selected) scheme.onPrimary else scheme.onSurfaceVariant, modifier = Modifier.size(15.dp)) }
    }
}
