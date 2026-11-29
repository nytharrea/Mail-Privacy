@file:Suppress("OPT_IN_IS_NOT_ENABLED", "EXPERIMENTAL_IS_NOT_ENABLED", "UNNECESSARY_OPT_IN")

package net.mailx.android.ui.screens

import androidx.compose.animation.*
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import net.mailx.android.core.uniffi.AliasRow
import net.mailx.android.core.uniffi.OverviewSnapshot
import net.mailx.android.core.uniffi.SubscriptionBanner
import net.mailx.android.core.uniffi.uniffiFormatGroupedInt
import net.mailx.android.ui.components.*
import net.mailx.android.ui.model.UiAlias
import net.mailx.android.ui.model.totalActivity
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.LocalReducedMotion
import net.mailx.android.ui.theme.MailxIcons

private fun fmtCount(n: Long): String = uniffiFormatGroupedInt(n)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HomeDashboardTab(
    snapshot: OverviewSnapshot,
    aliases: List<UiAlias>,
    aliasRowsById: Map<String, AliasRow> = emptyMap(),
    isLoading: Boolean = false,
    isQuickCreating: Boolean = false,
    defaultDomain: String,
    defaultFormat: String = "words",
    onRefresh: () -> Unit = {},
    onQuickCreateAlias: (onCreated: (String) -> Unit) -> Unit = {},
    onNavigateToFilter: (String) -> Unit,
    onOpenTrackersReport: () -> Unit = {},
    onOpenAccountSheet: () -> Unit = {},
    onSelectAlias: (UiAlias) -> Unit,
    onCopyOrWildcard: (UiAlias) -> Unit,
    onToggleEnabled: (UiAlias, Boolean) -> Unit,
    onTogglePinned: (UiAlias, Boolean) -> Unit = { _, _ -> },
    onOpenCreateAlias: () -> Unit,
    onRequestSwitchToWebSession: () -> Unit = {}
) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    val reducedMotion = LocalReducedMotion.current
    var chartMode by remember { mutableStateOf(RelayChartMode.CURVE) }
    var show90DayWindow by remember { mutableStateOf(false) }
    var selectedDayIdx by remember { mutableStateOf<Int?>(null) }
    var lastQuickCreated by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(lastQuickCreated) { if (lastQuickCreated != null) { delay(3200); lastQuickCreated = null } }

    val aliasLookup = remember(aliases) { aliases.associateBy { it.id } }
    val spotlightAliases = remember(snapshot.spotlightRows, aliasLookup, aliases) {
        snapshot.spotlightRows.mapNotNull { aliasLookup[it.id] }.ifEmpty {
            aliases.filter { it.deletedAt.isBlank() }
                .sortedWith(compareByDescending<UiAlias> { it.pinned }.thenByDescending { it.totalActivity })
                .take(5)
        }
    }

    PullToRefreshBox(isRefreshing = isLoading, onRefresh = onRefresh, modifier = Modifier.fillMaxSize()) {
        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 28.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            if (snapshot.subscriptionBanner !is SubscriptionBanner.None) {
                item(key = "sub_banner") { SubscriptionStatusBanner(snapshot.subscriptionBanner, onOpenAccountSheet) }
            }

            item(key = "compact_kpis") {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OverviewStatPill("Active", fmtCount(snapshot.activeAliases.toLong()), semantic.forwarded, Modifier.weight(1f)) { onNavigateToFilter("active") }
                        OverviewStatPill("Pinned", fmtCount(snapshot.pinnedAliases.toLong()), semantic.paused, Modifier.weight(1f)) { onNavigateToFilter("pinned_only") }
                        OverviewStatPill("Fwd", fmtCount(snapshot.forwards90d.toLong()), semantic.relay, Modifier.weight(1f)) { onNavigateToFilter("active_inactive") }
                        OverviewStatPill("Blk", fmtCount(snapshot.blocks90d.toLong()), scheme.error, Modifier.weight(1f)) { onNavigateToFilter(if (snapshot.highSpamAliases > 0u) "high_spam" else "active_inactive") }
                    }
                    if (!snapshot.isWebSession || snapshot.highSpamAliases > 0u || snapshot.brokenDomainAliases > 0u) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            if (!snapshot.isWebSession) MailxPillBadge("Access Key Lite", scheme.surfaceContainerHigh, scheme.onSurfaceVariant)
                            if (snapshot.highSpamAliases > 0u) {
                                Surface(onClick = { onNavigateToFilter("high_spam") }, shape = RoundedCornerShape(8.dp), color = scheme.errorContainer) {
                                    Text("${snapshot.highSpamAliases} high spam", style = MaterialTheme.typography.labelMedium, color = scheme.onErrorContainer, modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp))
                                }
                            }
                            if (snapshot.brokenDomainAliases > 0u) {
                                Surface(onClick = { onNavigateToFilter("broken_domain") }, shape = RoundedCornerShape(8.dp), color = semantic.pausedContainer) {
                                    Text("${snapshot.brokenDomainAliases} DNS issue", style = MaterialTheme.typography.labelMedium, color = semantic.onPausedContainer, modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp))
                                }
                            }
                        }
                    }
                }
            }

            item(key = "bento_deck") {
                Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    MailxCard(
                        radius = 16.dp, containerColor = scheme.surfaceContainerLow, spacing = 14.dp,
                        onClick = if (snapshot.canCreateAlias && !isQuickCreating) ({ onQuickCreateAlias { lastQuickCreated = it } }) else null,
                        modifier = Modifier.weight(0.58f).fillMaxHeight()
                    ) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Surface(shape = RoundedCornerShape(10.dp), color = if (lastQuickCreated != null) semantic.forwardedContainer else scheme.primary, modifier = Modifier.size(34.dp)) {
                                Box(contentAlignment = Alignment.Center) {
                                    if (isQuickCreating) CircularProgressIndicator(Modifier.size(16.dp), strokeWidth = 2.dp, color = scheme.onPrimary)
                                    else AnimatedContent(targetState = lastQuickCreated != null, transitionSpec = { if (reducedMotion) fadeIn(snap()).togetherWith(fadeOut(snap())) else fadeIn(tween(130)).togetherWith(fadeOut(tween(110))) }, label = "qc_icon") { created ->
                                        Icon(if (created) MailxIcons.Check else MailxIcons.Add, "Quick create alias", tint = if (created) semantic.onForwardedContainer else scheme.onPrimary, modifier = Modifier.size(18.dp))
                                    }
                                }
                            }
                            Text(defaultFormat.replaceFirstChar { it.uppercaseChar() }, style = MaterialTheme.typography.labelMedium, color = scheme.onSurfaceVariant)
                        }
                        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            Text(
                                text = when { !snapshot.canCreateAlias -> "Creation paused"; isQuickCreating -> "Creating alias..."; lastQuickCreated != null -> "Created & copied"; else -> "Quick Create & Copy" },
                                style = MaterialTheme.typography.titleSmall, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis
                            )
                            Text(lastQuickCreated ?: "@$defaultDomain", fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = if (lastQuickCreated != null) semantic.forwarded else scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }

                    MailxCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, spacing = 10.dp, onClick = onOpenTrackersReport, modifier = Modifier.weight(0.42f).fillMaxHeight()) {
                        Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
                            ProtectionFlagRow("Trackers", snapshot.trackersBlocked)
                            ProtectionFlagRow("OpenPGP", snapshot.pgpActive)
                            ProtectionFlagRow("No Banner", snapshot.headerStripped)
                        }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text("Trackers Report", style = MaterialTheme.typography.labelMedium, color = scheme.primary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Icon(MailxIcons.ChevronRight, null, tint = scheme.primary, modifier = Modifier.size(15.dp))
                        }
                    }
                }
            }

            item(key = "pinned_header") {
                MailxSectionHeader(if (snapshot.pinnedAliases > 0u) "Pinned Aliases" else "Active Aliases", countBadge = spotlightAliases.size, actionText = "View all", onActionClick = { onNavigateToFilter("active_inactive") })
            }
            item(key = "pinned_group") {
                if (isLoading && aliases.isEmpty()) MailxAliasSkeletonList(count = 4)
                else if (spotlightAliases.isEmpty()) EmptyStateBox(MailxIcons.AtSign, "No aliases yet", "Tap Quick Create above or create a custom alias to start relaying private mail.", "Create Alias", onOpenCreateAlias)
                else MailxSettingsGroupCard {
                    spotlightAliases.forEachIndexed { idx, alias ->
                        AliasCard(alias, aliasRow = aliasRowsById[alias.id], onClick = { onSelectAlias(alias) }, onCopyOrWildcard = { onCopyOrWildcard(alias) }, onToggleEnabled = { onToggleEnabled(alias, it) }, onTogglePinned = { onTogglePinned(alias, it) })
                        if (idx < spotlightAliases.lastIndex) MailxGroupDivider(startIndent = false)
                    }
                }
            }

            item(key = "relay_analytics") {
                MailxCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, spacing = 12.dp) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text("Relay Analytics", style = MaterialTheme.typography.titleSmall, color = scheme.onSurface)
                            val activePt = selectedDayIdx?.let { snapshot.dailyPoints.getOrNull(it) }
                            val caption = when {
                                !snapshot.isWebSession -> "Cached totals · 7D needs Web Session"
                                activePt != null -> "${activePt.dateIso} · ${activePt.forwards} fwd · ${activePt.blocks} blk"
                                show90DayWindow -> "90D · ${fmtCount(snapshot.totalEvents90d.toLong())} events"
                                else -> "7D · ${fmtCount(snapshot.weekTotalEvents.toLong())} events · tap chart"
                            }
                            Text(caption, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                        if (snapshot.isWebSession) {
                            Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                                Surface(onClick = { show90DayWindow = !show90DayWindow; selectedDayIdx = null }, shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh, modifier = Modifier.heightIn(min = 36.dp)) {
                                    Box(contentAlignment = Alignment.Center, modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)) {
                                        Text(if (show90DayWindow) "90D" else "7D", fontSize = 12.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                                    }
                                }
                                if (!show90DayWindow) {
                                    Surface(shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh) {
                                        Row(Modifier.padding(2.dp)) {
                                            ChartModeToggleIcon(chartMode == RelayChartMode.CURVE, MailxIcons.ChartCurve, "Curve chart") { chartMode = RelayChartMode.CURVE }
                                            ChartModeToggleIcon(chartMode == RelayChartMode.BARS, MailxIcons.ChartBars, "Paired bar chart") { chartMode = RelayChartMode.BARS }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if (!snapshot.isWebSession) {
                        MailxTelemetryBar(snapshot.forwards90d.toInt(), snapshot.replies90d.toInt(), snapshot.sends90d.toInt(), snapshot.blocks90d.toInt())
                        TextButton(onClick = onRequestSwitchToWebSession, contentPadding = PaddingValues(0.dp)) {
                            Text("Sign in with Email or Passkey for 7-day charts", style = MaterialTheme.typography.labelMedium, color = scheme.primary)
                        }
                    } else if (!show90DayWindow) {
                        RelayAnalyticsChart(snapshot.dailyPoints, chartMode, selectedDayIdx, { selectedDayIdx = it })
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                            LegendDot(semantic.forwarded, "Fwd", fmtCount(snapshot.weekForwards.toLong()))
                            LegendDot(scheme.error, "Blk", fmtCount(snapshot.weekBlocks.toLong()))
                            LegendDot(semantic.relay, "Out", fmtCount((snapshot.weekReplies + snapshot.weekSends).toLong()))
                        }
                    } else {
                        MailxTelemetryBar(snapshot.forwards90d.toInt(), snapshot.replies90d.toInt(), snapshot.sends90d.toInt(), snapshot.blocks90d.toInt())
                    }

                    HorizontalDivider(thickness = 0.75.dp, color = scheme.outlineVariant.copy(alpha = 0.6f))
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        MetricColumn("Forwarded", fmtCount(snapshot.forwards90d.toLong()), "${snapshot.deliveredRatePct}%", semantic.forwarded, Modifier.weight(1f))
                        MetricColumn("Blocked", fmtCount(snapshot.blocks90d.toLong()), "${snapshot.blockedRatePct}%", scheme.error, Modifier.weight(1f))
                        MetricColumn("Reply & Send", fmtCount((snapshot.replies90d + snapshot.sends90d).toLong()), "${snapshot.outboundRatePct}%", semantic.relay, Modifier.weight(1f))
                    }
                }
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
    Surface(onClick = onOpenAccount, shape = RoundedCornerShape(14.dp), color = bg, modifier = Modifier.fillMaxWidth()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 11.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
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
    Surface(onClick = onClick, shape = RoundedCornerShape(8.dp), color = if (selected) scheme.primary else Color.Transparent, modifier = Modifier.size(34.dp)) {
        Box(contentAlignment = Alignment.Center) { Icon(icon, contentDescription, tint = if (selected) scheme.onPrimary else scheme.onSurfaceVariant, modifier = Modifier.size(16.dp)) }
    }
}

@Composable
private fun MetricColumn(label: String, value: String, pct: String, dotColor: Color, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    Column(modifier, verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
            Box(Modifier.size(7.dp).clip(CircleShape).background(dotColor))
            Text(label, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        Row(verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
            Text(value, fontSize = 15.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.onSurface)
            Text(pct, fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant)
        }
    }
}

@Composable
private fun ProtectionFlagRow(label: String, active: Boolean) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
        Text(label, style = MaterialTheme.typography.bodySmall, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Box(Modifier.size(8.dp).clip(CircleShape).background(if (active) semantic.forwarded else scheme.outlineVariant))
    }
}

@Composable
private fun OverviewStatPill(
    label: String,
    value: String,
    dotColor: Color,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(12.dp),
        color = scheme.surfaceContainerLow,
        modifier = modifier
    ) {
        Column(Modifier.padding(horizontal = 10.dp, vertical = 9.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                Box(Modifier.size(6.dp).clip(CircleShape).background(dotColor))
                Text(label, fontSize = 11.sp, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            Text(value, fontSize = 15.sp, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, color = scheme.onSurface, maxLines = 1)
        }
    }
}
