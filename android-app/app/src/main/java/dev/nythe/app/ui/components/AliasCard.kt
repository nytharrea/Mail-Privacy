@file:Suppress("OPT_IN_IS_NOT_ENABLED", "EXPERIMENTAL_IS_NOT_ENABLED", "UNNECESSARY_OPT_IN")

package dev.nythe.app.ui.components

import androidx.compose.animation.*
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.uniffi.*
import dev.nythe.app.ui.model.UiAlias
import dev.nythe.app.ui.model.domainPart
import dev.nythe.app.ui.model.localPart
import dev.nythe.app.ui.theme.*
import kotlinx.coroutines.delay

@Composable
private fun toneColor(tone: String): Color {
    val scheme = MaterialTheme.colorScheme; val semantic = LocalNytheSemanticColors.current
    return when (tone) {
        "error" -> scheme.error; "paused" -> semantic.paused; "lab" -> semantic.lab
        "relay" -> semantic.relay; "forwarded" -> semantic.forwarded; else -> scheme.outline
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
    val semantic = LocalNytheSemanticColors.current
    val noteColor = LocalAliasNoteColor.current
    val isDark = LocalNytheDarkTheme.current
    var justCopied by remember { mutableStateOf(false) }
    LaunchedEffect(justCopied) { if (justCopied) { delay(1300); justCopied = false } }

    val isWildcard = aliasRow?.kind == AliasKind.WILDCARD || alias.wildcard
    val isInbound = aliasRow?.origin == AliasOrigin.INBOUND || alias.origin == 1
    val local = aliasRow?.local?.ifEmpty { alias.localPart } ?: alias.localPart
    val domain = aliasRow?.domain?.ifEmpty { alias.domainPart } ?: alias.domainPart
    val description = (aliasRow?.description ?: alias.description).trim()
    val forwards = aliasRow?.forwards?.toInt() ?: alias.forwards
    val blocks = aliasRow?.blocks?.toInt() ?: alias.blocks
    val isEnabled = aliasRow?.enabled ?: alias.enabled
    val isPinned = aliasRow?.pinned ?: alias.pinned
    val isDeleted = aliasRow?.deleted ?: alias.deletedAt.isNotBlank()
    val chipPair = when (val c = aliasRow?.chip) {
        is AliasChip.Deleted -> "deleted" to 0u; is AliasChip.BrokenDomain -> "broken_domain" to 0u
        is AliasChip.HighSpam -> "high_spam" to 0u; is AliasChip.Paused -> "paused" to c.daysLeft
        is AliasChip.Disabled -> "disabled" to 0u; is AliasChip.Wildcard -> "wildcard" to 0u; null -> "" to 0u
    }
    val status = remember(isEnabled, isWildcard, isInbound, isDeleted, chipPair, isDark) {
        uniffiPresentAliasStatus(isEnabled, isWildcard, isInbound, isDeleted, chipPair.first, chipPair.second, isDark)
    }
    val dotColor = Color(status.dotArgb.toInt())
    val showSecondLine = (isPinned && !isDeleted) || description.isNotEmpty() || status.inlineTag != null || forwards > 0 || blocks > 0
    val anim = if (reducedMotion) snap<Color>() else tween(140)
    val rowBg by animateColorAsState(if (isSelected) scheme.primaryContainer.copy(alpha = 0.45f) else scheme.surfaceContainerLow, anim, label = "abg")
    val actionBg by animateColorAsState(if (justCopied) scheme.primary else Color.Transparent, anim, label = "cbg")
    val actionTint by animateColorAsState(if (justCopied) scheme.onPrimary else scheme.onSurfaceVariant, anim, label = "ctint")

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
                    when {
                        isDeleted -> Icon(NytheIcons.Trash, "Deleted", tint = scheme.outline, modifier = Modifier.size(14.dp))
                        isWildcard -> Text("*", fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = dotColor)
                        else -> Box(Modifier.size(8.dp).clip(CircleShape).background(dotColor))
                    }
                }
                Spacer(Modifier.width(10.dp))
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    buildAnnotatedString {
                        val dec = if (isDeleted) TextDecoration.LineThrough else null
                        withStyle(SpanStyle(if (isEnabled && !isDeleted) scheme.onSurface else scheme.onSurfaceVariant, 14.sp, FontWeight.SemiBold, fontFamily = FontFamily.Monospace, textDecoration = dec)) { append(local) }
                        if (domain.isNotEmpty()) {
                            val domainTint = when {
                                isDeleted -> scheme.outline
                                isEnabled -> scheme.primary.copy(alpha = 0.88f)
                                else -> scheme.onSurfaceVariant
                            }
                            withStyle(SpanStyle(domainTint, 13.sp, FontWeight.Medium, fontFamily = FontFamily.Monospace, textDecoration = dec)) { append("@"); append(domain) }
                        }
                    },
                    style = NytheAddressStyle, maxLines = 1, overflow = TextOverflow.Ellipsis
                )
                if (showSecondLine) {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                        Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            if (isPinned && !isDeleted) Icon(NytheIcons.Pin, "Pinned", tint = scheme.primary, modifier = Modifier.size(12.dp))
                            if (description.isNotEmpty()) {
                                Surface(shape = RoundedCornerShape(6.dp), color = if (isDeleted) scheme.surfaceContainerHigh else noteColor.copy(alpha = 0.15f), modifier = Modifier.weight(1f, false)) {
                                    Text(description, fontSize = 12.sp, fontWeight = FontWeight.Medium, color = if (isDeleted) scheme.onSurfaceVariant else noteColor, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp))
                                }
                            }
                            status.inlineTag?.let { tag ->
                                if (description.isNotEmpty()) Text("·", style = MaterialTheme.typography.bodySmall, color = scheme.outline)
                                Text(tag, style = MaterialTheme.typography.labelMedium, color = toneColor(status.inlineTone), maxLines = 1)
                            }
                        }
                        if (forwards > 0 || blocks > 0) {
                            Spacer(Modifier.width(8.dp))
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                                if (forwards > 0) Text("$forwards", style = NytheMonoCounterStyle, color = scheme.onSurfaceVariant)
                                if (blocks > 0) Text("${blocks}b", style = NytheMonoCounterStyle, color = scheme.error)
                            }
                        }
                    }
                }
            }
            Box(
                Modifier.size(48.dp).clip(CircleShape).background(actionBg).combinedClickable(onClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    if (!isWildcard) justCopied = true
                    onCopyOrWildcard()
                }),
                contentAlignment = Alignment.Center
            ) {
                AnimatedContent(justCopied, transitionSpec = { if (reducedMotion) fadeIn(snap()).togetherWith(fadeOut(snap())) else fadeIn(tween(120)).togetherWith(fadeOut(tween(100))) }, label = "cp") { copied ->
                    Icon(when { copied -> NytheIcons.Check; isWildcard -> NytheIcons.Dice; else -> NytheIcons.Copy }, if (isWildcard) "Generate from ${alias.name}" else "Copy ${alias.name}", tint = actionTint, modifier = Modifier.size(19.dp))
                }
            }
        }
    }

    if (!swipeEnabled || selectionMode || isDeleted) {
        Box(modifier.fillMaxWidth()) { rowBody() }
    } else {
        val state = rememberSwipeToDismissBoxState(confirmValueChange = { target ->
            when (target) {
                SwipeToDismissBoxValue.StartToEnd -> { if (onTogglePinned != null) { haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove); onTogglePinned(!isPinned) }; false }
                SwipeToDismissBoxValue.EndToStart -> { haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove); onToggleEnabled(!isEnabled); false }
                SwipeToDismissBoxValue.Settled -> false
            }
        })
        SwipeToDismissBox(
            state = state, modifier = modifier.fillMaxWidth(),
            enableDismissFromStartToEnd = onTogglePinned != null, enableDismissFromEndToStart = true,
            backgroundContent = {
                val dir = state.dismissDirection
                val (bg, fg) = when (dir) {
                    SwipeToDismissBoxValue.StartToEnd -> scheme.primaryContainer to scheme.onPrimaryContainer
                    SwipeToDismissBoxValue.EndToStart -> if (isEnabled) scheme.errorContainer to scheme.onErrorContainer else scheme.primaryContainer to scheme.onPrimaryContainer
                    else -> Color.Transparent to Color.Transparent
                }
                Row(Modifier.fillMaxSize().background(bg).padding(horizontal = 20.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = if (dir == SwipeToDismissBoxValue.EndToStart) Arrangement.End else Arrangement.Start) {
                    if (dir == SwipeToDismissBoxValue.StartToEnd) {
                        Icon(NytheIcons.Pin, null, tint = fg, modifier = Modifier.size(18.dp)); Spacer(Modifier.width(8.dp))
                        Text(if (isPinned) "Unpin" else "Pin", style = MaterialTheme.typography.labelLarge, color = fg)
                    } else if (dir == SwipeToDismissBoxValue.EndToStart) {
                        Text(if (isEnabled) "Disable" else "Enable", style = MaterialTheme.typography.labelLarge, color = fg); Spacer(Modifier.width(8.dp))
                        Icon(if (isEnabled) NytheIcons.Pause else NytheIcons.Play, null, tint = fg, modifier = Modifier.size(18.dp))
                    }
                }
            },
            content = { rowBody() }
        )
    }
}
