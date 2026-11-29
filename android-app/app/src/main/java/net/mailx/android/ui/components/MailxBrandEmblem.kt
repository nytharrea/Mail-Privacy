package net.mailx.android.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import net.mailx.android.ui.theme.LocalMailxSemanticColors

/**
 * Pixel-matched Compose vector renderer of the Mailx Carbon Slate v3 Shield-Envelope +
 * Emerald Privacy Seal mark (matching `ic_mailx_web_mark.xml` and `ic_mailx_splash_mark.xml`).
 * Adapts automatically to Dark, AMOLED, Light, and custom Accent themes.
 */
@Composable
fun MailxBrandEmblem(
    modifier: Modifier = Modifier,
    size: Dp = 72.dp,
    primaryColor: Color = MaterialTheme.colorScheme.onSurface,
    surfaceColor: Color = MaterialTheme.colorScheme.surfaceContainerLow,
    innerBorderColor: Color = MaterialTheme.colorScheme.outlineVariant,
    accentSealColor: Color = LocalMailxSemanticColors.current.forwarded
) {
    Canvas(modifier = modifier.size(size)) {
        // Maps the canonical 108x108 artwork space (content box 31.5..76.5 x 26.5..81.5)
        // cleanly onto the composable bounds so Launch, VaultLock, and Setup stay pixel-aligned.
        val sc = this.size.minDimension / 108f
        val ox = (this.size.width - 108f * sc) / 2f
        val oy = (this.size.height - 108f * sc) / 2f

        fun x(v: Float) = ox + v * sc
        fun y(v: Float) = oy + v * sc

        // 1. Outer Vault Shield
        val outerShield = Path().apply {
            moveTo(x(54f), y(26.5f))
            lineTo(x(76.5f), y(34.8f))
            lineTo(x(76.5f), y(53.2f))
            cubicTo(x(76.5f), y(66.2f), x(67.2f), y(76.6f), x(54f), y(81.5f))
            cubicTo(x(40.8f), y(76.6f), x(31.5f), y(66.2f), x(31.5f), y(53.2f))
            lineTo(x(31.5f), y(34.8f))
            close()
        }
        drawPath(path = outerShield, color = surfaceColor)
        drawPath(
            path = outerShield,
            color = primaryColor,
            style = Stroke(
                width = 3.2f * sc,
                cap = StrokeCap.Round,
                join = StrokeJoin.Round
            )
        )

        // 2. Inner Architectural Bevel
        val innerShield = Path().apply {
            moveTo(x(54f), y(30.8f))
            lineTo(x(72.5f), y(37.6f))
            lineTo(x(72.5f), y(53.0f))
            cubicTo(x(72.5f), y(63.6f), x(64.8f), y(72.3f), x(54f), y(76.6f))
            cubicTo(x(43.2f), y(72.3f), x(35.5f), y(63.6f), x(35.5f), y(53.0f))
            lineTo(x(35.5f), y(37.6f))
            close()
        }
        drawPath(
            path = innerShield,
            color = innerBorderColor,
            style = Stroke(width = 1.0f * sc, join = StrokeJoin.Round)
        )

        // 3. Desaturated Emerald Privacy Seal Diamond
        val diamond = Path().apply {
            moveTo(x(54f), y(34.7f))
            lineTo(x(57.1f), y(37.8f))
            lineTo(x(54f), y(40.9f))
            lineTo(x(50.9f), y(37.8f))
            close()
        }
        drawPath(path = diamond, color = accentSealColor)

        // 4. Solid Relay Envelope
        drawRoundRect(
            color = primaryColor,
            topLeft = Offset(x(41.0f), y(45.6f)),
            size = Size(26.0f * sc, 17.6f * sc),
            cornerRadius = CornerRadius(3.0f * sc, 3.0f * sc)
        )

        // 5. Negative-Space Flap Chevron & Lower Corner Folds
        val flap = Path().apply {
            moveTo(x(42.0f), y(47.8f))
            lineTo(x(54.0f), y(56.4f))
            lineTo(x(66.0f), y(47.8f))
        }
        drawPath(
            path = flap,
            color = surfaceColor,
            style = Stroke(
                width = 3.0f * sc,
                cap = StrokeCap.Round,
                join = StrokeJoin.Round
            )
        )
        drawLine(
            color = surfaceColor,
            start = Offset(x(43.2f), y(61.0f)),
            end = Offset(x(49.1f), y(55.4f)),
            strokeWidth = 2.0f * sc,
            cap = StrokeCap.Round
        )
        drawLine(
            color = surfaceColor,
            start = Offset(x(64.8f), y(61.0f)),
            end = Offset(x(58.9f), y(55.4f)),
            strokeWidth = 2.0f * sc,
            cap = StrokeCap.Round
        )
    }
}
