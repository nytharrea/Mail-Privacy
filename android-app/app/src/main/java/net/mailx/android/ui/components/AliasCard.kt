@file:Suppress("OPT_IN_IS_NOT_ENABLED", "EXPERIMENTAL_IS_NOT_ENABLED", "UNNECESSARY_OPT_IN")

package net.mailx.android.ui.components

import androidx.compose.animation.*
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import net.mailx.android.core.uniffi.AliasChip
import net.mailx.android.core.uniffi.AliasKind
import net.mailx.android.core.uniffi.AliasOrigin
import net.mailx.android.core.uniffi.AliasRow
import net.mailx.android.ui.model.UiAlias
import net.mailx.android.ui.model.domainPart
import net.mailx.android.ui.model.localPart
import net.mailx.android.ui.theme.*

private data class StatusMeta(val dotColor: Color, val inlineTag: String?, val inlineColor: Color)

@Composable
private fun resolveStatusMeta(alias: UiAlias, aliasRow: AliasRow?): StatusMeta {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    val isEnabled = aliasRow?.enabled ?: alias.enabled
    val isWildcard = aliasRow?.kind == AliasKind.WILDCARD || alias.wildcard
    val isInbound = aliasRow?.origin == AliasOrigin.INBOUND || alias.origin == 1
    return when (val chip = aliasRow?.chip) {
        is AliasChip.BrokenDomain -> StatusMeta(scheme.error, "DNS issue", scheme.error)
        is AliasChip.HighSpam -> StatusMeta(scheme.error, "High spam", scheme.error)
        is AliasChip.Paused -> StatusMeta(semantic.paused, if (chip.daysLeft == 0u) "Paused" else "Paused ${chip.daysLeft}d", semantic.paused)
        is AliasChip.Disabled -> StatusMeta(scheme.outline, "Disabled", scheme.onSurfaceVariant)
        is AliasChip.Wildcard -> StatusMeta(semantic.lab, "Wildcard", semantic.lab)
        null -> when {
            !isEnabled -> StatusMeta(scheme.outline, "Disabled", scheme.onSurfaceVariant)
            isWildcard -> StatusMeta(semantic.lab, "Wildcard", semantic.lab)
            isInbound -> StatusMeta(semantic.forwarded, "Catch-all", semantic.relay)
            else -> StatusMeta(semantic.forwarded, null, scheme.onSurfaceVariant)
        }
    }
}

@OptIn(ExperimentalFoundationApi::class, ExperimentalMaterial3Api::class)
@Composable
fun AliasCard(
    alias: UiAlias,
    modifier: Modifier = Modifier,
    aliasRow: AliasRow? = null,
    selectionMode: Boolean = false,
    isSelected: Boolean = false,
    swipeEnabled: Boolean = true,
    onClick: () -> Unit,
    onLongClick: (() -> Unit)? = null,
    onToggleSelect: () -> Unit = {},
    onCopyOrWildcard: () -> Unit,
    onToggleEnabled: (Boolean) -> Unit = {},
    onTogglePinned: ((Boolean) -> Unit)? = null
) {
    val reducedMotion = LocalReducedMotion.current
    val haptic = LocalHapticFeedback.current
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    var justCopied by remember { mutableStateOf(false) }
    LaunchedEffect(justCopied) { if (justCopied) { delay(1300); justCopied = false } }

    val isWildcard = aliasRow?.kind == AliasKind.WILDCARD || alias.wildcard
    val local = aliasRow?.local?.ifEmpty { alias.localPart } ?: alias.localPart
    val domain = aliasRow?.domain?.ifEmpty { alias.domainPart } ?: alias.domainPart
    val description = (aliasRow?.description ?: alias.description).trim()
    val forwards = aliasRow?.forwards?.toInt() ?: alias.forwards
    val blocks = aliasRow?.blocks?.toInt() ?: alias.blocks
    val isEnabled = aliasRow?.enabled ?: alias.enabled
    val isPinned = aliasRow?.pinned ?: alias.pinned
    val isDeleted = aliasRow?.deleted ?: alias.deletedAt.isNotBlank()
    val status = resolveStatusMeta(alias, aliasRow)
    val animSpec = if (reducedMotion) snap<Color>() else tween(140)
    val rowBg by animateColorAsState(if (isSelected) scheme.primaryContainer.copy(alpha = 0.45f) else scheme.surfaceContainerLow, animSpec, label = "alias_bg")
    val actionBg by animateColorAsState(if (justCopied) semantic.forwardedContainer else Color.Transparent, animSpec, label = "copy_bg")
    val actionTint by animateColorAsState(if (justCopied) semantic.onForwardedContainer else scheme.onSurfaceVariant, animSpec, label = "copy_tint")

    val rowBody: @Composable () -> Unit = {
        Row(
            modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 62.dp).background(rowBg)
                .combinedClickable(
                    onClick = { if (selectionMode) onToggleSelect() else onClick() },
                    onLongClick = { if (!selectionMode && onLongClick != null) { haptic.performHapticFeedback(HapticFeedbackType.LongPress); onLongClick() } }
                ).padding(start = 14.dp, end = 4.dp, top = 9.dp, bottom = 9.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            if (selectionMode) {
                Checkbox(isSelected, { onToggleSelect() }, modifier = Modifier.padding(end = 6.dp))
            } else {
                Box(Modifier.width(16.dp), contentAlignment = Alignment.Center) {
                    if (isWildcard) Text("*", fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = status.dotColor)
                    else Box(Modifier.size(8.dp).clip(CircleShape).background(status.dotColor))
                }
                Spacer(Modifier.width(10.dp))
            }

            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    text = buildAnnotatedString {
                        withStyle(SpanStyle(color = if (isEnabled) scheme.onSurface else scheme.onSurfaceVariant, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Medium, fontSize = 14.sp)) { append(local) }
                        if (domain.isNotEmpty()) withStyle(SpanStyle(color = scheme.onSurfaceVariant, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Normal, fontSize = 13.sp)) { append("@"); append(domain) }
                    },
                    style = MailxAddressStyle, maxLines = 1, overflow = TextOverflow.Ellipsis
                )
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                    Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        if (isPinned) Icon(MailxIcons.Pin, "Pinned", tint = scheme.onSurfaceVariant, modifier = Modifier.size(12.dp))
                        if (description.isNotEmpty()) Text(description, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false))
                        if (status.inlineTag != null) {
                            if (description.isNotEmpty()) Text("·", style = MaterialTheme.typography.bodySmall, color = scheme.outline)
                            Text(status.inlineTag, style = MaterialTheme.typography.labelMedium, color = status.inlineColor, maxLines = 1)
                        } else if (description.isEmpty()) Text("Active", style = MaterialTheme.typography.bodySmall, color = scheme.outline, maxLines = 1)
                    }
                    if (forwards > 0 || blocks > 0) {
                        Spacer(Modifier.width(8.dp))
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            if (forwards > 0) Text("$forwards", style = MailxMonoCounterStyle, color = scheme.onSurfaceVariant)
                            if (blocks > 0) Text("${blocks}b", style = MailxMonoCounterStyle, color = scheme.error)
                        }
                    }
                }
            }

            Box(
                modifier = Modifier.size(48.dp).clip(CircleShape).background(actionBg).combinedClickable(onClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    if (!isWildcard) justCopied = true
                    onCopyOrWildcard()
                }),
                contentAlignment = Alignment.Center
            ) {
                AnimatedContent(
                    targetState = justCopied,
                    transitionSpec = { if (reducedMotion) fadeIn(snap()).togetherWith(fadeOut(snap())) else fadeIn(tween(120)).togetherWith(fadeOut(tween(100))) },
                    label = "copy_icon"
                ) { copied ->
                    Icon(
                        imageVector = when { copied -> MailxIcons.Check; isWildcard -> MailxIcons.Dice; else -> MailxIcons.Copy },
                        contentDescription = if (isWildcard) "Generate from ${alias.name}" else "Copy ${alias.name}",
                        tint = actionTint, modifier = Modifier.size(19.dp)
                    )
                }
            }
        }
    }

    if (!swipeEnabled || selectionMode || isDeleted) {
        Box(modifier.fillMaxWidth()) { rowBody() }
    } else {
        val dismissState = rememberSwipeToDismissBoxState(confirmValueChange = { target ->
            when (target) {
                SwipeToDismissBoxValue.StartToEnd -> {
                    if (onTogglePinned != null) { haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove); onTogglePinned(!isPinned) }
                    false
                }
                SwipeToDismissBoxValue.EndToStart -> {
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove); onToggleEnabled(!isEnabled); false
                }
                SwipeToDismissBoxValue.Settled -> false
            }
        })
        SwipeToDismissBox(
            state = dismissState, modifier = modifier.fillMaxWidth(),
            enableDismissFromStartToEnd = onTogglePinned != null, enableDismissFromEndToStart = true,
            backgroundContent = {
                val dir = dismissState.dismissDirection
                val (bg, fg) = when (dir) {
                    SwipeToDismissBoxValue.StartToEnd -> scheme.primaryContainer to scheme.onPrimaryContainer
                    SwipeToDismissBoxValue.EndToStart -> if (isEnabled) semantic.pausedContainer to semantic.onPausedContainer else semantic.forwardedContainer to semantic.onForwardedContainer
                    else -> Color.Transparent to Color.Transparent
                }
                Row(
                    Modifier.fillMaxSize().background(bg).padding(horizontal = 20.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = if (dir == SwipeToDismissBoxValue.EndToStart) Arrangement.End else Arrangement.Start
                ) {
                    if (dir == SwipeToDismissBoxValue.StartToEnd) {
                        Icon(MailxIcons.Pin, null, tint = fg, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(8.dp))
                        Text(if (isPinned) "Unpin" else "Pin", style = MaterialTheme.typography.labelLarge, color = fg)
                    } else if (dir == SwipeToDismissBoxValue.EndToStart) {
                        Text(if (isEnabled) "Disable" else "Enable", style = MaterialTheme.typography.labelLarge, color = fg)
                        Spacer(Modifier.width(8.dp))
                        Icon(if (isEnabled) MailxIcons.Pause else MailxIcons.Play, null, tint = fg, modifier = Modifier.size(18.dp))
                    }
                }
            },
            content = { rowBody() }
        )
    }
}
