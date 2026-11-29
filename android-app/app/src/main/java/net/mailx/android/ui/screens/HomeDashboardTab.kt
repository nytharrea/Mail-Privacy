@file:Suppress("OPT_IN_IS_NOT_ENABLED", "EXPERIMENTAL_IS_NOT_ENABLED", "UNNECESSARY_OPT_IN")

package net.mailx.android.ui.screens

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import net.mailx.android.core.uniffi.AliasRow
import net.mailx.android.core.uniffi.OverviewSnapshot
import net.mailx.android.core.uniffi.SubscriptionBanner
import net.mailx.android.ui.components.AliasCard
import net.mailx.android.ui.components.EmptyStateBox
import net.mailx.android.ui.components.LegendDot
import net.mailx.android.ui.components.MailxAliasSkeletonList
import net.mailx.android.ui.components.MailxGroupDivider
import net.mailx.android.ui.components.MailxSectionHeader
import net.mailx.android.ui.components.MailxSettingsGroupCard
import net.mailx.android.ui.components.MailxTelemetryBar
import net.mailx.android.ui.components.RelayAnalyticsChart
import net.mailx.android.ui.components.RelayChartMode
import net.mailx.android.ui.model.UiAlias
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.LocalReducedMotion
import net.mailx.android.ui.theme.MailxIcons
import java.text.NumberFormat
import java.util.Locale

private fun formatCount(n: Long): String = NumberFormat.getIntegerInstance(Locale.US).format(n)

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

    LaunchedEffect(lastQuickCreated) {
        if (lastQuickCreated != null) {
            delay(3200)
            lastQuickCreated = null
        }
    }

    val aliasLookup = remember(aliases) { aliases.associateBy { it.id } }
    val spotlightAliases = remember(snapshot.spotlightRows, aliasLookup, aliases) {
        val fromRust = snapshot.spotlightRows.mapNotNull { aliasLookup[it.id] }
        if (fromRust.isNotEmpty()) {
            fromRust
        } else {
            aliases
                .filter { it.deletedAt.isBlank() }
                .sortedWith(compareByDescending<UiAlias> { it.pinned }.thenByDescending { it.totalActivity })
                .take(5)
        }
    }

    PullToRefreshBox(
        isRefreshing = isLoading,
        onRefresh = onRefresh,
        modifier = Modifier.fillMaxSize()
    ) {
        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 92.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            // 1. Honest Subscription Status Banner (from Rust GET /v1/sub parser)
            if (snapshot.subscriptionBanner !is SubscriptionBanner.None) {
                item(key = "sub_banner") {
                    SubscriptionStatusBanner(
                        banner = snapshot.subscriptionBanner,
                        onOpenAccount = onOpenAccountSheet
                    )
                }
            }

            // 2. Open Editorial Hero (no enclosing box, no fake score!)
            item(key = "editorial_hero") {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 2.dp, vertical = 4.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp)
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            text = if (snapshot.isWebSession) "90-Day Relay Volume" else "Alias Relay Summary",
                            style = MaterialTheme.typography.labelLarge,
                            color = scheme.onSurfaceVariant
                        )
                        if (!snapshot.isWebSession) {
                            Surface(
                                shape = RoundedCornerShape(8.dp),
                                color = scheme.surfaceContainerHigh
                            ) {
                                Text(
                                    text = "Access Key Lite",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = scheme.onSurfaceVariant,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp)
                                )
                            }
                        }
                    }

                    Row(
                        verticalAlignment = Alignment.Bottom,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Text(
                            text = formatCount(snapshot.totalEvents90d.toLong()),
                            style = MaterialTheme.typography.displayMedium,
                            color = scheme.onSurface
                        )
                        Text(
                            text = "events relayed",
                            style = MaterialTheme.typography.bodyMedium,
                            color = scheme.onSurfaceVariant,
                            modifier = Modifier.padding(bottom = 7.dp)
                        )
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            text = "${snapshot.activeAliases} active · ${snapshot.pinnedAliases} pinned",
                            style = MaterialTheme.typography.bodySmall,
                            color = scheme.onSurfaceVariant
                        )
                        if (snapshot.highSpamAliases > 0u) {
                            Surface(
                                onClick = { onNavigateToFilter("high_spam") },
                                shape = RoundedCornerShape(8.dp),
                                color = scheme.errorContainer
                            ) {
                                Text(
                                    text = "${snapshot.highSpamAliases} high spam",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = scheme.onErrorContainer,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                                )
                            }
                        }
                        if (snapshot.brokenDomainAliases > 0u) {
                            Surface(
                                onClick = { onNavigateToFilter("broken_domain") },
                                shape = RoundedCornerShape(8.dp),
                                color = semantic.pausedContainer
                            ) {
                                Text(
                                    text = "${snapshot.brokenDomainAliases} DNS issue",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = semantic.onPausedContainer,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                                )
                            }
                        }
                    }
                }
            }

            // 3. Unified Relay Analytics Card (7D interactive Curve | Bars + 90D Breakdown)
            item(key = "relay_analytics") {
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(16.dp),
                    color = scheme.surfaceContainerLow,
                    border = BorderStroke(0.75.dp, scheme.outlineVariant)
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(14.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column {
                                Text(
                                    text = "Relay Analytics",
                                    style = MaterialTheme.typography.titleSmall,
                                    color = scheme.onSurface
                                )
                                val activePt = selectedDayIdx?.let { snapshot.dailyPoints.getOrNull(it) }
                                val caption = when {
                                    !snapshot.isWebSession -> "Totals from cached aliases · 7D timeline needs Web Session"
                                    activePt != null -> "${activePt.dateIso} · ${activePt.forwards} fwd · ${activePt.blocks} blk · ${activePt.replies + activePt.sends} out"
                                    show90DayWindow -> "Last 90 days · ${formatCount(snapshot.totalEvents90d.toLong())} events"
                                    else -> "Last 7 days · ${formatCount(snapshot.weekTotalEvents.toLong())} events · tap chart to inspect"
                                }
                                Text(
                                    text = caption,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = scheme.onSurfaceVariant,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }

                            if (snapshot.isWebSession) {
                                Row(
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    // 7D / 90D window pill
                                    Surface(
                                        onClick = {
                                            show90DayWindow = !show90DayWindow
                                            selectedDayIdx = null
                                        },
                                        shape = RoundedCornerShape(10.dp),
                                        color = scheme.surfaceContainerHigh,
                                        modifier = Modifier.heightIn(min = 36.dp)
                                    ) {
                                        Box(
                                            contentAlignment = Alignment.Center,
                                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)
                                        ) {
                                            Text(
                                                text = if (show90DayWindow) "90D" else "7D",
                                                fontSize = 12.sp,
                                                fontFamily = FontFamily.Monospace,
                                                fontWeight = FontWeight.SemiBold,
                                                color = scheme.onSurface
                                            )
                                        }
                                    }

                                    // Curve | Bars switcher
                                    if (!show90DayWindow) {
                                        Surface(
                                            shape = RoundedCornerShape(10.dp),
                                            color = scheme.surfaceContainerHigh
                                        ) {
                                            Row(modifier = Modifier.padding(2.dp)) {
                                                ChartModeToggleIcon(
                                                    selected = chartMode == RelayChartMode.CURVE,
                                                    icon = MailxIcons.ChartCurve,
                                                    contentDescription = "Curve chart",
                                                    onClick = { chartMode = RelayChartMode.CURVE }
                                                )
                                                ChartModeToggleIcon(
                                                    selected = chartMode == RelayChartMode.BARS,
                                                    icon = MailxIcons.ChartBars,
                                                    contentDescription = "Paired bar chart",
                                                    onClick = { chartMode = RelayChartMode.BARS }
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        if (!snapshot.isWebSession) {
                            MailxTelemetryBar(
                                forwards = snapshot.forwards90d.toInt(),
                                replies = snapshot.replies90d.toInt(),
                                sends = snapshot.sends90d.toInt(),
                                blocks = snapshot.blocks90d.toInt()
                            )
                            TextButton(
                                onClick = onRequestSwitchToWebSession,
                                contentPadding = PaddingValues(0.dp)
                            ) {
                                Text(
                                    text = "Sign in with Email or Passkey for 7-day charts",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = scheme.primary
                                )
                            }
                        } else if (!show90DayWindow) {
                            RelayAnalyticsChart(
                                points = snapshot.dailyPoints,
                                mode = chartMode,
                                selectedIndex = selectedDayIdx,
                                onSelectIndex = { selectedDayIdx = it }
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(14.dp)
                            ) {
                                LegendDot(
                                    color = semantic.forwarded,
                                    label = "Fwd",
                                    value = formatCount(snapshot.weekForwards.toLong())
                                )
                                LegendDot(
                                    color = scheme.error,
                                    label = "Blk",
                                    value = formatCount(snapshot.weekBlocks.toLong())
                                )
                                LegendDot(
                                    color = semantic.relay,
                                    label = "Out",
                                    value = formatCount((snapshot.weekReplies + snapshot.weekSends).toLong())
                                )
                            }
                        } else {
                            MailxTelemetryBar(
                                forwards = snapshot.forwards90d.toInt(),
                                replies = snapshot.replies90d.toInt(),
                                sends = snapshot.sends90d.toInt(),
                                blocks = snapshot.blocks90d.toInt()
                            )
                        }

                        HorizontalDivider(
                            thickness = 0.75.dp,
                            color = scheme.outlineVariant.copy(alpha = 0.6f)
                        )

                        // 3-up real percentage strip (zero fake score)
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            MetricColumn(
                                label = "Forwarded",
                                value = formatCount(snapshot.forwards90d.toLong()),
                                pct = "${snapshot.deliveredRatePct}%",
                                dotColor = semantic.forwarded,
                                modifier = Modifier.weight(1f)
                            )
                            MetricColumn(
                                label = "Blocked",
                                value = formatCount(snapshot.blocks90d.toLong()),
                                pct = "${snapshot.blockedRatePct}%",
                                dotColor = scheme.error,
                                modifier = Modifier.weight(1f)
                            )
                            MetricColumn(
                                label = "Reply & Send",
                                value = formatCount((snapshot.replies90d + snapshot.sends90d).toLong()),
                                pct = "${snapshot.outboundRatePct}%",
                                dotColor = semantic.relay,
                                modifier = Modifier.weight(1f)
                            )
                        }
                    }
                }
            }

            // 4. 60/40 Asymmetric Bento Deck: Real Quick Create & Copy | Real Server Flags + Trackers
            item(key = "bento_deck") {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    // Left (60%): Real 1-Tap Quick Create & Copy via Rust
                    Surface(
                        modifier = Modifier
                            .weight(0.58f)
                            .fillMaxHeight()
                            .clip(RoundedCornerShape(16.dp))
                            .clickable(enabled = snapshot.canCreateAlias && !isQuickCreating) {
                                onQuickCreateAlias { created ->
                                    lastQuickCreated = created
                                }
                            },
                        shape = RoundedCornerShape(16.dp),
                        color = scheme.surfaceContainerLow,
                        border = BorderStroke(0.75.dp, scheme.outlineVariant)
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(14.dp),
                            verticalArrangement = Arrangement.SpaceBetween
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(10.dp),
                                    color = if (lastQuickCreated != null) {
                                        semantic.forwardedContainer
                                    } else {
                                        scheme.primary
                                    },
                                    modifier = Modifier.size(34.dp)
                                ) {
                                    Box(contentAlignment = Alignment.Center) {
                                        if (isQuickCreating) {
                                            CircularProgressIndicator(
                                                modifier = Modifier.size(16.dp),
                                                strokeWidth = 2.dp,
                                                color = scheme.onPrimary
                                            )
                                        } else {
                                            AnimatedContent(
                                                targetState = lastQuickCreated != null,
                                                transitionSpec = {
                                                    if (reducedMotion) {
                                                        fadeIn(snap()).togetherWith(fadeOut(snap()))
                                                    } else {
                                                        fadeIn(tween(130)).togetherWith(fadeOut(tween(110)))
                                                    }
                                                },
                                                label = "quick_create_icon"
                                            ) { created ->
                                                Icon(
                                                    imageVector = if (created) MailxIcons.Check else MailxIcons.Add,
                                                    contentDescription = "Quick create alias",
                                                    tint = if (created) semantic.onForwardedContainer else scheme.onPrimary,
                                                    modifier = Modifier.size(18.dp)
                                                )
                                            }
                                        }
                                    }
                                }
                                Text(
                                    text = defaultFormat.replaceFirstChar { it.uppercaseChar() },
                                    style = MaterialTheme.typography.labelMedium,
                                    color = scheme.onSurfaceVariant
                                )
                            }

                            Spacer(modifier = Modifier.height(14.dp))

                            Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                                Text(
                                    text = when {
                                        !snapshot.canCreateAlias -> "Creation paused"
                                        isQuickCreating -> "Creating alias..."
                                        lastQuickCreated != null -> "Created & copied"
                                        else -> "Quick Create & Copy"
                                    },
                                    style = MaterialTheme.typography.titleSmall,
                                    color = scheme.onSurface,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                                Text(
                                    text = lastQuickCreated ?: "@$defaultDomain",
                                    fontSize = 12.sp,
                                    fontFamily = FontFamily.Monospace,
                                    color = if (lastQuickCreated != null) semantic.forwarded else scheme.onSurfaceVariant,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                    }

                    // Right (40%): 3 Real Server Flags + Trackers Report link
                    Surface(
                        modifier = Modifier
                            .weight(0.42f)
                            .fillMaxHeight()
                            .clip(RoundedCornerShape(16.dp))
                            .clickable(onClick = onOpenTrackersReport),
                        shape = RoundedCornerShape(16.dp),
                        color = scheme.surfaceContainerLow,
                        border = BorderStroke(0.75.dp, scheme.outlineVariant)
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(14.dp),
                            verticalArrangement = Arrangement.SpaceBetween
                        ) {
                            Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
                                ProtectionFlagRow("Trackers", snapshot.trackersBlocked)
                                ProtectionFlagRow("OpenPGP", snapshot.pgpActive)
                                ProtectionFlagRow("No Banner", snapshot.headerStripped)
                            }
                            Spacer(modifier = Modifier.height(10.dp))
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(
                                    text = "Trackers Report",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = scheme.primary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                                Icon(
                                    imageVector = MailxIcons.ChevronRight,
                                    contentDescription = null,
                                    tint = scheme.primary,
                                    modifier = Modifier.size(15.dp)
                                )
                            }
                        }
                    }
                }
            }

            // 5. Pinned & Spotlight Aliases
            item(key = "pinned_header") {
                MailxSectionHeader(
                    title = if (snapshot.pinnedAliases > 0u) "Pinned Aliases" else "Active Aliases",
                    countBadge = spotlightAliases.size,
                    actionText = "View all",
                    onActionClick = { onNavigateToFilter("active_inactive") }
                )
            }

            item(key = "pinned_group") {
                if (isLoading && aliases.isEmpty()) {
                    MailxAliasSkeletonList(count = 4)
                } else if (spotlightAliases.isEmpty()) {
                    EmptyStateBox(
                        icon = MailxIcons.AtSign,
                        title = "No aliases yet",
                        subtitle = "Tap Quick Create above or create a custom alias to start relaying private mail.",
                        actionLabel = "Create Alias",
                        onActionClick = onOpenCreateAlias
                    )
                } else {
                    MailxSettingsGroupCard {
                        spotlightAliases.forEachIndexed { idx, alias ->
                            AliasCard(
                                alias = alias,
                                aliasRow = aliasRowsById[alias.id],
                                onClick = { onSelectAlias(alias) },
                                onCopyOrWildcard = { onCopyOrWildcard(alias) },
                                onToggleEnabled = { enabled -> onToggleEnabled(alias, enabled) },
                                onTogglePinned = { pinned -> onTogglePinned(alias, pinned) }
                            )
                            if (idx < spotlightAliases.lastIndex) {
                                MailxGroupDivider(startIndent = false)
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SubscriptionStatusBanner(
    banner: SubscriptionBanner,
    onOpenAccount: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current

    val (container, content, title, subtitle) = when (banner) {
        is SubscriptionBanner.GracePeriod -> Quad(
            semantic.pausedContainer,
            semantic.onPausedContainer,
            "Subscription in grace period",
            "Renew soon to keep creating new aliases."
        )
        is SubscriptionBanner.LimitedAccess -> Quad(
            scheme.errorContainer,
            scheme.onErrorContainer,
            "Limited access mode",
            "New alias creation is disabled until subscription is renewed."
        )
        is SubscriptionBanner.PendingDelete -> Quad(
            scheme.errorContainer,
            scheme.onErrorContainer,
            "Account scheduled for deletion",
            "Subscription was terminated. Review account status."
        )
        is SubscriptionBanner.Outage -> Quad(
            semantic.pausedContainer,
            semantic.onPausedContainer,
            "Subscription sync delayed",
            "Billing verification is temporarily delayed; service remains active."
        )
        SubscriptionBanner.None -> return
    }

    Surface(
        onClick = onOpenAccount,
        shape = RoundedCornerShape(14.dp),
        color = container,
        modifier = Modifier.fillMaxWidth()
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 11.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Icon(
                imageVector = MailxIcons.Alert,
                contentDescription = null,
                tint = content,
                modifier = Modifier.size(18.dp)
            )
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.SemiBold,
                    color = content
                )
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodySmall,
                    color = content.copy(alpha = 0.88f)
                )
            }
            Icon(
                imageVector = MailxIcons.ChevronRight,
                contentDescription = null,
                tint = content,
                modifier = Modifier.size(16.dp)
            )
        }
    }
}

private data class Quad<A, B, C, D>(val first: A, val second: B, val third: C, val fourth: D)

@Composable
private fun ChartModeToggleIcon(
    selected: Boolean,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    contentDescription: String,
    onClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(8.dp),
        color = if (selected) scheme.primary else Color.Transparent,
        modifier = Modifier.size(34.dp)
    ) {
        Box(contentAlignment = Alignment.Center) {
            Icon(
                imageVector = icon,
                contentDescription = contentDescription,
                tint = if (selected) scheme.onPrimary else scheme.onSurfaceVariant,
                modifier = Modifier.size(16.dp)
            )
        }
    }
}

@Composable
private fun MetricColumn(
    label: String,
    value: String,
    pct: String,
    dotColor: Color,
    modifier: Modifier = Modifier
) {
    val scheme = MaterialTheme.colorScheme
    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.spacedBy(2.dp)
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(5.dp)
        ) {
            Box(
                modifier = Modifier
                    .size(7.dp)
                    .clip(CircleShape)
                    .background(dotColor)
            )
            Text(
                text = label,
                style = MaterialTheme.typography.bodySmall,
                color = scheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
        Row(
            verticalAlignment = Alignment.Bottom,
            horizontalArrangement = Arrangement.spacedBy(5.dp)
        ) {
            Text(
                text = value,
                fontSize = 15.sp,
                fontFamily = FontFamily.Monospace,
                fontWeight = FontWeight.Bold,
                color = scheme.onSurface
            )
            Text(
                text = pct,
                fontSize = 12.sp,
                fontFamily = FontFamily.Monospace,
                color = scheme.onSurfaceVariant
            )
        }
    }
}

@Composable
private fun ProtectionFlagRow(label: String, active: Boolean) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.bodySmall,
            color = scheme.onSurface,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
        Box(
            modifier = Modifier
                .size(8.dp)
                .clip(CircleShape)
                .background(if (active) semantic.forwarded else scheme.outlineVariant)
        )
    }
}
