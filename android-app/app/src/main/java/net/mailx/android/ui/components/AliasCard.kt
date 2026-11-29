@file:Suppress("OPT_IN_IS_NOT_ENABLED", "EXPERIMENTAL_IS_NOT_ENABLED", "UNNECESSARY_OPT_IN")

package net.mailx.android.ui.components

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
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
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.LocalReducedMotion
import net.mailx.android.ui.theme.MailxAddressStyle
import net.mailx.android.ui.theme.MailxIcons
import net.mailx.android.ui.theme.MailxMonoCounterStyle

private data class StatusMeta(
    val dotColor: Color,
    val inlineTag: String?,
    val inlineColor: Color
)

@Composable
private fun resolveStatusMeta(
    alias: UiAlias,
    aliasRow: AliasRow?
): StatusMeta {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current
    val chip = aliasRow?.chip
    val isEnabled = aliasRow?.enabled ?: alias.enabled
    val isWildcard = aliasRow?.kind == AliasKind.WILDCARD || alias.wildcard
    val isInbound = aliasRow?.origin == AliasOrigin.INBOUND || alias.rawJson.optInt("origin", 0) == 1

    return when (chip) {
        is AliasChip.BrokenDomain -> StatusMeta(
            dotColor = scheme.error,
            inlineTag = "DNS issue",
            inlineColor = scheme.error
        )
        is AliasChip.HighSpam -> StatusMeta(
            dotColor = scheme.error,
            inlineTag = "High spam",
            inlineColor = scheme.error
        )
        is AliasChip.Paused -> StatusMeta(
            dotColor = semantic.paused,
            inlineTag = if (chip.daysLeft == 0u) "Paused" else "Paused ${chip.daysLeft}d",
            inlineColor = semantic.paused
        )
        is AliasChip.Disabled -> StatusMeta(
            dotColor = scheme.outline,
            inlineTag = "Disabled",
            inlineColor = scheme.onSurfaceVariant
        )
        is AliasChip.Wildcard -> StatusMeta(
            dotColor = semantic.lab,
            inlineTag = "Wildcard",
            inlineColor = semantic.lab
        )
        null -> when {
            !isEnabled -> StatusMeta(
                dotColor = scheme.outline,
                inlineTag = "Disabled",
                inlineColor = scheme.onSurfaceVariant
            )
            isWildcard -> StatusMeta(
                dotColor = semantic.lab,
                inlineTag = "Wildcard",
                inlineColor = semantic.lab
            )
            isInbound -> StatusMeta(
                dotColor = semantic.forwarded,
                inlineTag = "Catch-all",
                inlineColor = semantic.relay
            )
            else -> StatusMeta(
                dotColor = semantic.forwarded,
                inlineTag = null,
                inlineColor = scheme.onSurfaceVariant
            )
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
    LaunchedEffect(justCopied) {
        if (justCopied) {
            delay(1300)
            justCopied = false
        }
    }

    val isWildcard = aliasRow?.kind == AliasKind.WILDCARD || alias.wildcard
    val localPart = aliasRow?.local?.ifEmpty { alias.localPart } ?: alias.localPart
    val domainPart = aliasRow?.domain?.ifEmpty { alias.domainPart } ?: alias.domainPart
    val description = (aliasRow?.description ?: alias.description).trim()
    val forwards = aliasRow?.forwards?.toInt() ?: alias.forwards
    val blocks = aliasRow?.blocks?.toInt() ?: alias.blocks
    val isEnabled = aliasRow?.enabled ?: alias.enabled
    val isPinned = aliasRow?.pinned ?: alias.pinned
    val isDeleted = aliasRow?.deleted ?: alias.deletedAt.isNotBlank()
    val status = resolveStatusMeta(alias, aliasRow)

    val rowBg by animateColorAsState(
        targetValue = if (isSelected) {
            scheme.primaryContainer.copy(alpha = 0.45f)
        } else {
            scheme.surfaceContainerLow
        },
        animationSpec = if (reducedMotion) snap() else tween(140),
        label = "alias_row_bg"
    )

    val rowBody: @Composable () -> Unit = {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .defaultMinSize(minHeight = 62.dp)
                .background(rowBg)
                .combinedClickable(
                    onClick = { if (selectionMode) onToggleSelect() else onClick() },
                    onLongClick = {
                        if (!selectionMode && onLongClick != null) {
                            haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                            onLongClick()
                        }
                    }
                )
                .padding(start = 14.dp, end = 4.dp, top = 9.dp, bottom = 9.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            if (selectionMode) {
                Checkbox(
                    checked = isSelected,
                    onCheckedChange = { onToggleSelect() },
                    modifier = Modifier.padding(end = 6.dp)
                )
            } else {
                Box(
                    modifier = Modifier.width(16.dp),
                    contentAlignment = Alignment.Center
                ) {
                    if (isWildcard) {
                        Text(
                            text = "*",
                            fontFamily = FontFamily.Monospace,
                            fontWeight = FontWeight.Bold,
                            fontSize = 16.sp,
                            color = status.dotColor
                        )
                    } else {
                        Box(
                            modifier = Modifier
                                .size(8.dp)
                                .clip(CircleShape)
                                .background(status.dotColor)
                        )
                    }
                }
                Spacer(modifier = Modifier.width(10.dp))
            }

            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                // Line 1: Full untruncated monospace address
                Text(
                    text = buildAnnotatedString {
                        withStyle(
                            SpanStyle(
                                color = if (isEnabled) scheme.onSurface else scheme.onSurfaceVariant,
                                fontFamily = FontFamily.Monospace,
                                fontWeight = FontWeight.Medium,
                                fontSize = 14.sp
                            )
                        ) {
                            append(localPart)
                        }
                        if (domainPart.isNotEmpty()) {
                            withStyle(
                                SpanStyle(
                                    color = scheme.onSurfaceVariant,
                                    fontFamily = FontFamily.Monospace,
                                    fontWeight = FontWeight.Normal,
                                    fontSize = 13.sp
                                )
                            ) {
                                append("@")
                                append(domainPart)
                            }
                        }
                    },
                    style = MailxAddressStyle,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )

                // Line 2: Description + inline status (left) | mono stats (right)
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Row(
                        modifier = Modifier.weight(1f),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        if (isPinned) {
                            Icon(
                                imageVector = MailxIcons.Pin,
                                contentDescription = "Pinned",
                                tint = scheme.onSurfaceVariant,
                                modifier = Modifier.size(12.dp)
                            )
                        }
                        if (description.isNotEmpty()) {
                            Text(
                                text = description,
                                style = MaterialTheme.typography.bodySmall,
                                color = scheme.onSurfaceVariant,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f, fill = false)
                            )
                        }
                        if (status.inlineTag != null) {
                            if (description.isNotEmpty()) {
                                Text(
                                    text = "·",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = scheme.outline
                                )
                            }
                            Text(
                                text = status.inlineTag,
                                style = MaterialTheme.typography.labelMedium,
                                color = status.inlineColor,
                                maxLines = 1
                            )
                        } else if (description.isEmpty()) {
                            Text(
                                text = "Active",
                                style = MaterialTheme.typography.bodySmall,
                                color = scheme.outline,
                                maxLines = 1
                            )
                        }
                    }

                    if (forwards > 0 || blocks > 0) {
                        Spacer(modifier = Modifier.width(8.dp))
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            if (forwards > 0) {
                                Text(
                                    text = "$forwards",
                                    style = MailxMonoCounterStyle,
                                    color = scheme.onSurfaceVariant
                                )
                            }
                            if (blocks > 0) {
                                Text(
                                    text = "${blocks}b",
                                    style = MailxMonoCounterStyle,
                                    color = scheme.error
                                )
                            }
                        }
                    }
                }
            }

            // Trailing 48x48dp ghost copy morph button
            val actionBg by animateColorAsState(
                targetValue = if (justCopied) semantic.forwardedContainer else Color.Transparent,
                animationSpec = if (reducedMotion) snap() else tween(140),
                label = "copy_action_bg"
            )
            val actionTint by animateColorAsState(
                targetValue = if (justCopied) semantic.onForwardedContainer else scheme.onSurfaceVariant,
                animationSpec = if (reducedMotion) snap() else tween(140),
                label = "copy_action_tint"
            )

            Box(
                modifier = Modifier
                    .size(48.dp)
                    .clip(CircleShape)
                    .background(actionBg)
                    .combinedClickable(
                        onClick = {
                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            if (!isWildcard) justCopied = true
                            onCopyOrWildcard()
                        }
                    ),
                contentAlignment = Alignment.Center
            ) {
                AnimatedContent(
                    targetState = justCopied,
                    transitionSpec = {
                        if (reducedMotion) {
                            fadeIn(snap()).togetherWith(fadeOut(snap()))
                        } else {
                            fadeIn(tween(120)).togetherWith(fadeOut(tween(100)))
                        }
                    },
                    label = "copy_icon_anim"
                ) { copied ->
                    Icon(
                        imageVector = when {
                            copied -> MailxIcons.Check
                            isWildcard -> MailxIcons.Dice
                            else -> MailxIcons.Copy
                        },
                        contentDescription = if (isWildcard) {
                            "Generate from ${alias.name}"
                        } else {
                            "Copy ${alias.name}"
                        },
                        tint = actionTint,
                        modifier = Modifier.size(19.dp)
                    )
                }
            }
        }
    }

    if (!swipeEnabled || selectionMode || isDeleted) {
        Box(modifier = modifier.fillMaxWidth()) { rowBody() }
    } else {
        val dismissState = rememberSwipeToDismissBoxState(
            confirmValueChange = { target ->
                when (target) {
                    SwipeToDismissBoxValue.StartToEnd -> {
                        if (onTogglePinned != null) {
                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            onTogglePinned(!isPinned)
                        }
                        false
                    }
                    SwipeToDismissBoxValue.EndToStart -> {
                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                        onToggleEnabled(!isEnabled)
                        false
                    }
                    SwipeToDismissBoxValue.Settled -> false
                }
            }
        )
        SwipeToDismissBox(
            state = dismissState,
            modifier = modifier.fillMaxWidth(),
            enableDismissFromStartToEnd = onTogglePinned != null,
            enableDismissFromEndToStart = true,
            backgroundContent = {
                val direction = dismissState.dismissDirection
                val bg = when (direction) {
                    SwipeToDismissBoxValue.StartToEnd -> scheme.primaryContainer
                    SwipeToDismissBoxValue.EndToStart -> if (isEnabled) semantic.pausedContainer else semantic.forwardedContainer
                    else -> Color.Transparent
                }
                val fg = when (direction) {
                    SwipeToDismissBoxValue.StartToEnd -> scheme.onPrimaryContainer
                    SwipeToDismissBoxValue.EndToStart -> if (isEnabled) semantic.onPausedContainer else semantic.onForwardedContainer
                    else -> Color.Transparent
                }
                Row(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(bg)
                        .padding(horizontal = 20.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = if (direction == SwipeToDismissBoxValue.EndToStart) {
                        Arrangement.End
                    } else {
                        Arrangement.Start
                    }
                ) {
                    if (direction == SwipeToDismissBoxValue.StartToEnd) {
                        Icon(
                            imageVector = MailxIcons.Pin,
                            contentDescription = null,
                            tint = fg,
                            modifier = Modifier.size(18.dp)
                        )
                        Spacer(modifier = Modifier.width(8.dp))
                        Text(
                            text = if (isPinned) "Unpin" else "Pin",
                            style = MaterialTheme.typography.labelLarge,
                            color = fg
                        )
                    } else if (direction == SwipeToDismissBoxValue.EndToStart) {
                        Text(
                            text = if (isEnabled) "Disable" else "Enable",
                            style = MaterialTheme.typography.labelLarge,
                            color = fg
                        )
                        Spacer(modifier = Modifier.width(8.dp))
                        Icon(
                            imageVector = if (isEnabled) MailxIcons.Pause else MailxIcons.Play,
                            contentDescription = null,
                            tint = fg,
                            modifier = Modifier.size(18.dp)
                        )
                    }
                }
            },
            content = { rowBody() }
        )
    }
}
