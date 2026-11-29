package net.mailx.android.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.*
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import net.mailx.android.ui.theme.LocalReducedMotion
import net.mailx.android.ui.theme.MailxIcons

@Composable
fun mailxSwitchColors() = SwitchDefaults.colors(
    checkedThumbColor = MaterialTheme.colorScheme.onPrimary,
    checkedTrackColor = MaterialTheme.colorScheme.primary,
    checkedBorderColor = MaterialTheme.colorScheme.primary,
    uncheckedThumbColor = MaterialTheme.colorScheme.onSurfaceVariant,
    uncheckedTrackColor = MaterialTheme.colorScheme.surfaceContainerHighest.copy(alpha = 0.72f),
    uncheckedBorderColor = MaterialTheme.colorScheme.outlineVariant
)

@Composable
fun mailxTextFieldColors() = OutlinedTextFieldDefaults.colors(
    focusedContainerColor = MaterialTheme.colorScheme.surfaceContainer,
    unfocusedContainerColor = MaterialTheme.colorScheme.surfaceContainerLow,
    disabledContainerColor = MaterialTheme.colorScheme.surfaceContainerLow.copy(alpha = 0.5f),
    focusedBorderColor = MaterialTheme.colorScheme.primary,
    unfocusedBorderColor = MaterialTheme.colorScheme.outlineVariant,
    focusedLabelColor = MaterialTheme.colorScheme.primary,
    unfocusedLabelColor = MaterialTheme.colorScheme.onSurfaceVariant
)

@Composable
fun MailxPrimaryButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    icon: ImageVector? = null,
    enabled: Boolean = true,
    isDestructive: Boolean = false,
    accentColor: Color = MaterialTheme.colorScheme.primary,
    height: Dp = 48.dp
) {
    val reducedMotion = LocalReducedMotion.current
    val interactionSource = remember { MutableInteractionSource() }
    val isPressed by interactionSource.collectIsPressedAsState()
    val corner by animateDpAsState(if (isPressed && !reducedMotion) 10.dp else 14.dp, if (reducedMotion) snap() else tween(140), label = "pbtn_c")
    val scale by animateFloatAsState(if (isPressed && enabled && !reducedMotion) 0.975f else 1f, if (reducedMotion) snap() else tween(140), label = "pbtn_s")
    val bg = if (isDestructive) MaterialTheme.colorScheme.error else accentColor
    val fg = if (isDestructive) MaterialTheme.colorScheme.onError else MaterialTheme.colorScheme.onPrimary
    val shape = RoundedCornerShape(corner)
    Box(
        modifier = modifier.heightIn(min = height).graphicsLayer { scaleX = scale; scaleY = scale; alpha = if (enabled) 1f else 0.45f }
            .clip(shape).background(bg, shape).clickable(interactionSource, null, enabled, onClick = onClick)
            .padding(horizontal = 18.dp, vertical = 10.dp),
        contentAlignment = Alignment.Center
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (icon != null) Icon(icon, null, tint = fg, modifier = Modifier.size(18.dp))
            Text(text, style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold, color = fg, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

@Composable
fun MailxTonalButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    icon: ImageVector? = null,
    enabled: Boolean = true,
    accentColor: Color = MaterialTheme.colorScheme.primary,
    height: Dp = 48.dp
) {
    val reducedMotion = LocalReducedMotion.current
    val interactionSource = remember { MutableInteractionSource() }
    val isPressed by interactionSource.collectIsPressedAsState()
    val scale by animateFloatAsState(if (isPressed && enabled && !reducedMotion) 0.975f else 1f, if (reducedMotion) snap() else tween(140), label = "tbtn_s")
    val shape = RoundedCornerShape(14.dp)
    Surface(
        modifier = modifier.heightIn(min = height).graphicsLayer { scaleX = scale; scaleY = scale; alpha = if (enabled) 1f else 0.45f }
            .clip(shape).clickable(interactionSource, null, enabled, onClick = onClick),
        shape = shape, color = MaterialTheme.colorScheme.surfaceContainerHigh,
        border = BorderStroke(0.75.dp, MaterialTheme.colorScheme.outlineVariant), tonalElevation = 0.dp
    ) {
        Row(Modifier.padding(horizontal = 16.dp, vertical = 10.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.Center) {
            if (icon != null) { Icon(icon, null, tint = accentColor, modifier = Modifier.size(17.dp)); Spacer(Modifier.width(8.dp)) }
            Text(text, style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

@Composable
fun MailxSegmentedControl(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    compact: Boolean = false,
    badges: List<Int?> = emptyList()
) {
    val reducedMotion = LocalReducedMotion.current
    val scheme = MaterialTheme.colorScheme
    Surface(
        modifier = modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp),
        color = scheme.surfaceContainerLow, border = BorderStroke(0.75.dp, scheme.outlineVariant), tonalElevation = 0.dp
    ) {
        Row(Modifier.fillMaxWidth().padding(3.dp), horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
            options.forEachIndexed { idx, label ->
                val selected = idx == selectedIndex
                val anim = if (reducedMotion) snap<Color>() else tween(150)
                val bg by animateColorAsState(if (selected) scheme.primary else Color.Transparent, anim, label = "seg_bg_$idx")
                val fg by animateColorAsState(if (selected) scheme.onPrimary else scheme.onSurfaceVariant, anim, label = "seg_fg_$idx")
                val badge = badges.getOrNull(idx)
                val src = remember { MutableInteractionSource() }
                Box(
                    modifier = Modifier.weight(1f).heightIn(min = if (compact) 36.dp else 42.dp).clip(RoundedCornerShape(11.dp))
                        .background(bg).clickable(src, null) { onSelect(idx) }
                        .padding(horizontal = if (compact) 10.dp else 12.dp, vertical = if (compact) 7.dp else 9.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                        Text(label, fontSize = if (compact) 12.sp else 13.sp, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium, color = fg, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        if (badge != null) {
                            Surface(shape = RoundedCornerShape(50), color = if (selected) scheme.onPrimary.copy(alpha = 0.16f) else scheme.surfaceContainerHigh) {
                                Text(badge.toString(), fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = if (selected) scheme.onPrimary else scheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 6.dp, vertical = 1.dp))
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun MailxSettingsGroupCard(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    Surface(
        modifier = modifier.fillMaxWidth(), shape = RoundedCornerShape(16.dp),
        color = MaterialTheme.colorScheme.surfaceContainerLow,
        border = BorderStroke(0.75.dp, MaterialTheme.colorScheme.outlineVariant), tonalElevation = 0.dp
    ) { Column(Modifier.fillMaxWidth(), content = content) }
}

@Composable
fun MailxGroupDivider(startIndent: Boolean = true) {
    HorizontalDivider(Modifier.padding(start = if (startIndent) 56.dp else 16.dp, end = 16.dp), thickness = 0.75.dp, color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.6f))
}

@Composable
fun MailxStatTile(
    title: String,
    value: String,
    icon: ImageVector,
    modifier: Modifier = Modifier,
    accentColor: Color = MaterialTheme.colorScheme.primary,
    progressFraction: Float = 0f,
    onClick: (() -> Unit)? = null
) {
    val shape = RoundedCornerShape(16.dp)
    Surface(
        modifier = modifier.fillMaxWidth().clip(shape).then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier),
        shape = shape, color = MaterialTheme.colorScheme.surfaceContainerLow,
        border = BorderStroke(0.75.dp, MaterialTheme.colorScheme.outlineVariant), tonalElevation = 0.dp
    ) {
        Box(Modifier.fillMaxWidth()) {
            if (progressFraction > 0f) Box(Modifier.matchParentSize().fillMaxWidth(progressFraction.coerceIn(0f, 1f)).background(accentColor.copy(alpha = 0.08f)))
            Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Icon(icon, title, tint = accentColor, modifier = Modifier.size(18.dp))
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(value, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(title, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }
}

@Composable
fun MailxSectionRow(
    title: String,
    description: String? = null,
    startIcon: ImageVector? = null,
    endIcon: ImageVector? = null,
    showSwitch: Boolean = false,
    switchChecked: Boolean = false,
    onSwitchChange: ((Boolean) -> Unit)? = null,
    isAlert: Boolean = false,
    accentColor: Color? = null,
    iconTint: Color? = null,
    trailingBadge: String? = null,
    grouped: Boolean = false,
    enabled: Boolean = true,
    modifier: Modifier = Modifier,
    onClick: (() -> Unit)? = null
) {
    val scheme = MaterialTheme.colorScheme
    val isDestructive = isAlert || accentColor == scheme.error
    val resolvedTint = when {
        isDestructive -> scheme.error
        showSwitch && !switchChecked && accentColor == null && iconTint == null -> scheme.onSurfaceVariant
        else -> accentColor ?: iconTint ?: scheme.primary
    }
    val resolvedBg = if (isDestructive) scheme.errorContainer.copy(alpha = 0.4f) else scheme.surfaceContainerHigh
    val clickMod = if (enabled && (onClick != null || (showSwitch && onSwitchChange != null))) {
        Modifier.clickable { if (onClick != null) onClick() else onSwitchChange?.invoke(!switchChecked) }
    } else Modifier

    val rowContent: @Composable () -> Unit = {
        Row(Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            if (startIcon != null) {
                MailxIconBox(startIcon, resolvedTint, resolvedBg, size = 34.dp)
                Spacer(Modifier.width(12.dp))
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(title, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = if (isDestructive) scheme.error else scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                if (!description.isNullOrBlank()) Text(description, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
            if (!trailingBadge.isNullOrBlank() && !showSwitch) {
                Spacer(Modifier.width(8.dp))
                Surface(shape = RoundedCornerShape(8.dp), color = scheme.surfaceContainerHigh) {
                    Text(trailingBadge, style = MaterialTheme.typography.labelMedium, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.widthIn(max = 140.dp).padding(horizontal = 8.dp, vertical = 4.dp))
                }
            }
            if (endIcon != null && !showSwitch) {
                Spacer(Modifier.width(8.dp))
                Icon(endIcon, null, tint = scheme.onSurfaceVariant, modifier = Modifier.size(16.dp))
            }
            if (showSwitch) {
                Spacer(Modifier.width(10.dp))
                Switch(switchChecked, if (enabled) onSwitchChange else null, enabled = enabled, colors = mailxSwitchColors())
            }
        }
    }

    if (grouped) {
        Box(modifier.fillMaxWidth().alpha(if (enabled) 1f else 0.48f).then(clickMod)) { rowContent() }
    } else {
        val shape = RoundedCornerShape(16.dp)
        Surface(
            modifier = modifier.fillMaxWidth().alpha(if (enabled) 1f else 0.48f).clip(shape).then(clickMod),
            shape = shape, color = scheme.surfaceContainerLow, border = BorderStroke(0.75.dp, scheme.outlineVariant), tonalElevation = 0.dp
        ) { rowContent() }
    }
}

@Composable
fun MailxSectionHeader(
    title: String,
    countBadge: Int? = null,
    isLoading: Boolean = false,
    actionText: String? = null,
    onActionClick: (() -> Unit)? = null,
    modifier: Modifier = Modifier
) {
    val scheme = MaterialTheme.colorScheme
    Row(modifier.fillMaxWidth().padding(horizontal = 2.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (countBadge != null && countBadge > 0) {
                Surface(shape = RoundedCornerShape(8.dp), color = scheme.surfaceContainerHigh) {
                    Text(countBadge.toString(), style = MaterialTheme.typography.labelMedium, color = scheme.onSurface, modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp))
                }
            }
            if (isLoading) CircularProgressIndicator(Modifier.size(14.dp), strokeWidth = 1.75.dp, color = scheme.primary)
        }
        if (actionText != null && onActionClick != null) {
            TextButton(onClick = onActionClick, contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp), modifier = Modifier.heightIn(min = 36.dp)) {
                Text(actionText, style = MaterialTheme.typography.labelMedium, fontWeight = FontWeight.SemiBold, color = scheme.primary)
            }
        }
    }
}

@Composable
fun MailxAccessKeyLockedCard(featureTitle: String, detail: String, onSignOutToSwitch: () -> Unit, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    MailxCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, contentPadding = PaddingValues(20.dp), spacing = 10.dp, modifier = modifier) {
        Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(10.dp)) {
            MailxIconBox(MailxIcons.Lock, scheme.onSurfaceVariant, scheme.surfaceContainerHigh, size = 44.dp)
            Text("Access Key Lite · $featureTitle", style = MaterialTheme.typography.titleMedium, color = scheme.onSurface, textAlign = TextAlign.Center)
            Text(detail, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center)
            Spacer(Modifier.height(2.dp))
            MailxTonalButton("Sign in with Email or Passkey", onSignOutToSwitch, icon = MailxIcons.Key)
        }
    }
}

@Composable
fun MailxModernDialog(
    title: String,
    subtitle: String? = null,
    icon: ImageVector? = null,
    iconTint: Color = MaterialTheme.colorScheme.primary,
    confirmText: String? = null,
    confirmEnabled: Boolean = true,
    isDestructive: Boolean = false,
    onConfirm: (() -> Unit)? = null,
    dismissText: String? = "Cancel",
    onDismiss: () -> Unit,
    extraDismissAction: (@Composable RowScope.() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit
) {
    val reducedMotion = LocalReducedMotion.current
    val scheme = MaterialTheme.colorScheme
    var entered by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { entered = true }
    val scale by animateFloatAsState(if (entered || reducedMotion) 1f else 0.95f, if (reducedMotion) snap() else tween(150), label = "dlg_s")
    val alpha by animateFloatAsState(if (entered || reducedMotion) 1f else 0f, if (reducedMotion) snap() else tween(140), label = "dlg_a")

    Dialog(onDismissRequest = onDismiss, properties = DialogProperties(usePlatformDefaultWidth = false)) {
        Surface(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp).widthIn(max = 420.dp).graphicsLayer { scaleX = scale; scaleY = scale; this.alpha = alpha },
            shape = RoundedCornerShape(24.dp), color = scheme.surfaceContainer, border = BorderStroke(0.75.dp, scheme.outlineVariant), shadowElevation = 12.dp
        ) {
            Column(Modifier.fillMaxWidth().padding(20.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    if (icon != null) {
                        val tint = if (isDestructive) scheme.error else iconTint
                        MailxIconBox(icon, tint, tint.copy(alpha = 0.14f), size = 40.dp)
                    }
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(title, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        if (!subtitle.isNullOrBlank()) Text(subtitle, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                }
                Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp), content = content)
                if (confirmText != null || dismissText != null || extraDismissAction != null) {
                    Row(Modifier.fillMaxWidth().padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End), verticalAlignment = Alignment.CenterVertically) {
                        if (extraDismissAction != null) { extraDismissAction(); Spacer(Modifier.weight(1f)) }
                        if (dismissText != null) {
                            FilledTonalButton(
                                onClick = onDismiss, shape = RoundedCornerShape(12.dp),
                                colors = ButtonDefaults.filledTonalButtonColors(containerColor = scheme.surfaceContainerHigh, contentColor = scheme.onSurface),
                                modifier = Modifier.heightIn(min = 44.dp), contentPadding = PaddingValues(horizontal = 16.dp, vertical = 10.dp)
                            ) { Text(dismissText, style = MaterialTheme.typography.labelLarge) }
                        }
                        if (confirmText != null && onConfirm != null) {
                            MailxPrimaryButton(confirmText, onConfirm, enabled = confirmEnabled, isDestructive = isDestructive, height = 44.dp)
                        }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun <T> MailxOptionPickerDialog(
    title: String,
    subtitle: String? = null,
    options: List<Pair<T, String>>,
    selectedKey: T,
    onSelect: (T) -> Unit,
    onDismiss: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    MailxSheetScaffold(title = title, subtitle = subtitle, onDismiss = onDismiss, scrollable = false) {
        Surface(shape = RoundedCornerShape(16.dp), color = scheme.surfaceContainer, border = BorderStroke(0.75.dp, scheme.outlineVariant), modifier = Modifier.fillMaxWidth().heightIn(max = 380.dp)) {
            Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(6.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                options.forEach { (key, label) ->
                    val selected = key == selectedKey
                    val rowBg by animateColorAsState(if (selected) scheme.primaryContainer else Color.Transparent, tween(140), label = "pick_bg")
                    Surface(onClick = { onSelect(key) }, shape = RoundedCornerShape(12.dp), color = rowBg, modifier = Modifier.fillMaxWidth()) {
                        Row(Modifier.fillMaxWidth().heightIn(min = 48.dp).padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                            Text(label, style = MaterialTheme.typography.bodyMedium, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal, color = if (selected) scheme.onPrimaryContainer else scheme.onSurface, modifier = Modifier.weight(1f))
                            if (selected) Icon(MailxIcons.Check, "Selected", tint = scheme.onPrimaryContainer, modifier = Modifier.size(18.dp))
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun EmptyStateBox(icon: ImageVector, title: String, subtitle: String, actionLabel: String? = null, onActionClick: (() -> Unit)? = null) {
    val scheme = MaterialTheme.colorScheme
    MailxCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, contentPadding = PaddingValues(horizontal = 24.dp, vertical = 28.dp), modifier = Modifier.padding(vertical = 6.dp)) {
        Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
            MailxIconBox(icon, scheme.onSurfaceVariant, scheme.surfaceContainerHigh, size = 44.dp)
            Spacer(Modifier.height(2.dp))
            Text(title, style = MaterialTheme.typography.titleMedium, color = scheme.onSurface, textAlign = TextAlign.Center)
            Text(subtitle, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center)
            if (actionLabel != null && onActionClick != null) {
                Spacer(Modifier.height(6.dp))
                MailxPrimaryButton(actionLabel, onActionClick, icon = MailxIcons.Add, height = 44.dp)
            }
        }
    }
}

@Composable
fun MailxAliasCardSkeleton(modifier: Modifier = Modifier) {
    val reducedMotion = LocalReducedMotion.current
    val pulseAlpha = if (reducedMotion) 0.55f else rememberInfiniteTransition(label = "sk").animateFloat(0.38f, 0.78f, infiniteRepeatable(tween(900), RepeatMode.Reverse), label = "sk_a").value
    val scheme = MaterialTheme.colorScheme
    Row(modifier.fillMaxWidth().height(62.dp).alpha(pulseAlpha).padding(horizontal = 14.dp, vertical = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(8.dp).clip(CircleShape).background(scheme.surfaceContainerHighest))
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Box(Modifier.fillMaxWidth(0.68f).height(13.dp).clip(RoundedCornerShape(4.dp)).background(scheme.surfaceContainerHighest))
            Box(Modifier.fillMaxWidth(0.42f).height(11.dp).clip(RoundedCornerShape(4.dp)).background(scheme.surfaceContainerHigh))
        }
        Spacer(Modifier.width(8.dp))
        Box(Modifier.size(32.dp).clip(CircleShape).background(scheme.surfaceContainerHigh))
    }
}

@Composable
fun MailxAliasSkeletonList(count: Int = 5, modifier: Modifier = Modifier) {
    MailxSettingsGroupCard(modifier = modifier) {
        repeat(count) { idx ->
            MailxAliasCardSkeleton()
            if (idx < count - 1) MailxGroupDivider(startIndent = false)
        }
    }
}
