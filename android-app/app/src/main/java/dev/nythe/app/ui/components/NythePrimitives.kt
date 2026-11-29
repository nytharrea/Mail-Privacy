package dev.nythe.app.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.uniffi.uniffiQuickNotePresets
import dev.nythe.app.ui.theme.LocalAliasNoteColor
import dev.nythe.app.ui.theme.NytheIcons

/** Shared Carbon Slate v3 surface card, badge, input field, selector, and mono scroll box primitives. */
@Composable
fun NytheCard(
    modifier: Modifier = Modifier,
    radius: Dp = 15.dp,
    containerColor: Color = MaterialTheme.colorScheme.surfaceContainer,
    borderColor: Color = MaterialTheme.colorScheme.outlineVariant,
    onClick: (() -> Unit)? = null,
    contentPadding: PaddingValues = PaddingValues(14.dp),
    spacing: Dp = 8.dp,
    content: @Composable ColumnScope.() -> Unit
) {
    val shape = RoundedCornerShape(radius)
    Surface(
        shape = shape,
        color = containerColor,
        border = BorderStroke(0.75.dp, borderColor),
        modifier = modifier
            .fillMaxWidth()
            .then(if (onClick != null) Modifier.clip(shape).clickable(onClick = onClick) else Modifier)
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(contentPadding),
            verticalArrangement = Arrangement.spacedBy(spacing),
            content = content
        )
    }
}

@Composable
fun NythePillBadge(
    text: String,
    containerColor: Color,
    contentColor: Color,
    modifier: Modifier = Modifier
) {
    Surface(shape = RoundedCornerShape(7.dp), color = containerColor, modifier = modifier) {
        Text(
            text = text,
            fontSize = 12.sp,
            fontWeight = FontWeight.SemiBold,
            color = contentColor,
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp)
        )
    }
}

@Composable
fun NytheInputField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String? = null,
    placeholder: String? = null,
    isPassword: Boolean = false,
    isError: Boolean = false,
    singleLine: Boolean = true,
    minLines: Int = 1,
    maxLines: Int = if (singleLine) 1 else 9,
    trailingIcon: (@Composable () -> Unit)? = null,
    modifier: Modifier = Modifier
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        label = label?.let { { Text(it) } },
        placeholder = placeholder?.let { { Text(it, fontSize = 12.sp) } },
        visualTransformation = if (isPassword) PasswordVisualTransformation() else VisualTransformation.None,
        isError = isError,
        singleLine = singleLine,
        minLines = minLines,
        maxLines = maxLines,
        trailingIcon = trailingIcon,
        shape = RoundedCornerShape(12.dp),
        colors = nytheTextFieldColors(),
        modifier = modifier.fillMaxWidth()
    )
}

@Composable
fun NythePickerRow(
    text: String,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(11.dp),
        color = scheme.surfaceContainer,
        border = BorderStroke(0.75.dp, scheme.outlineVariant),
        modifier = modifier.fillMaxWidth()
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 13.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(text = text, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = scheme.onSurface, modifier = Modifier.weight(1f))
            Icon(NytheIcons.ChevronDown, contentDescription = null, tint = scheme.onSurfaceVariant)
        }
    }
}

@Composable
fun NytheSelectChip(
    text: String,
    selected: Boolean,
    containerColor: Color,
    contentColor: Color,
    borderColor: Color,
    monospace: Boolean = false,
    showCheck: Boolean = false,
    onClick: () -> Unit
) {
    Surface(onClick = onClick, shape = RoundedCornerShape(12.dp), color = containerColor, border = BorderStroke(0.75.dp, borderColor)) {
        Row(Modifier.padding(horizontal = 13.dp, vertical = 9.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(text, fontSize = 13.sp, fontFamily = if (monospace) FontFamily.Monospace else FontFamily.Default, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium, color = contentColor)
            if (showCheck && selected) Icon(NytheIcons.Check, null, tint = contentColor, modifier = Modifier.size(14.dp))
        }
    }
}

@Composable
fun NytheMonoScrollBox(text: String, modifier: Modifier = Modifier) {
    Surface(
        shape = RoundedCornerShape(11.dp),
        color = MaterialTheme.colorScheme.surfaceContainerLow,
        modifier = modifier.fillMaxWidth().heightIn(max = 260.dp)
    ) {
        Column(modifier = Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(12.dp)) {
            SelectionContainer {
                Text(text = text, fontFamily = FontFamily.Monospace, fontSize = 12.sp)
            }
        }
    }
}

@Composable
fun NytheIconBox(
    icon: ImageVector,
    tint: Color,
    containerColor: Color = MaterialTheme.colorScheme.surfaceContainerHigh,
    size: Dp = 36.dp
) {
    Surface(shape = RoundedCornerShape(10.dp), color = containerColor, modifier = Modifier.size(size)) {
        Box(contentAlignment = Alignment.Center) {
            Icon(imageVector = icon, contentDescription = null, tint = tint, modifier = Modifier.size(18.dp))
        }
    }
}

@Composable
fun NytheQuickNotePresetsRow(
    selectedNote: String,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    val scheme = MaterialTheme.colorScheme
    val noteColor = LocalAliasNoteColor.current
    val presets = remember { uniffiQuickNotePresets() }
    Row(
        modifier = modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(7.dp)
    ) {
        presets.forEach { preset ->
            val selected = selectedNote.trim().equals(preset, ignoreCase = true)
            Surface(
                onClick = { onSelect(if (selected) "" else preset) },
                shape = RoundedCornerShape(9.dp),
                color = if (selected) noteColor.copy(alpha = 0.18f) else scheme.surfaceContainerLow,
                border = BorderStroke(0.75.dp, if (selected) noteColor else scheme.outlineVariant)
            ) {
                Text(
                    text = preset,
                    fontSize = 12.sp,
                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                    color = if (selected) noteColor else scheme.onSurfaceVariant,
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)
                )
            }
        }
    }
}
