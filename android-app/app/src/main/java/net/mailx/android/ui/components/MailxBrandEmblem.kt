package net.mailx.android.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import net.mailx.android.ui.theme.LocalMailxAppIcon
import net.mailx.android.ui.theme.LocalMailxDarkTheme
import net.mailx.android.ui.theme.MailxAppIcon

/**
 * Pixel-matched Compose vector renderer of the Mailx Envelope-Slash mark (matching the
 * `ic_launcher_fg_*` adaptive icons and `ic_mailx_splash_mark.xml`).
 *
 * Supports animated splash choreography:
 * - [slashProgress] in `0f..1f` sweeps the diagonal knockout + crimson slash top-right to bottom-left.
 * - [accentProgress] in `0f..1f` ignites the upper-left corner, flap arm, and inward `>` chevron.
 */
@Composable
fun MailxBrandEmblem(
    modifier: Modifier = Modifier,
    size: Dp = 72.dp,
    appIcon: MailxAppIcon = LocalMailxAppIcon.current,
    useDarkTile: Boolean = true,
    showSquircleTile: Boolean = true,
    slashProgress: Float = 1f,
    accentProgress: Float = 1f
) {
    val isDarkTheme = LocalMailxDarkTheme.current
    val darkPalette = useDarkTile || isDarkTheme
    val bgColor = if (darkPalette) appIcon.darkBg else appIcon.lightBg
    val envelopeColor = if (darkPalette) appIcon.darkEnvelope else appIcon.lightEnvelope
    val leftAccentColor = if (darkPalette) appIcon.darkLeftAccent else appIcon.lightLeftAccent
    val slashColor = if (darkPalette) appIcon.darkSlash else appIcon.lightSlash

    Canvas(modifier = modifier.size(size)) {
        val side = this.size.minDimension
        val sc = side / 108f
        val ox = (this.size.width - 108f * sc) / 2f
        val oy = (this.size.height - 108f * sc) / 2f

        // Squircle container (matches launcher adaptive icon framing)
        val artScale = if (showSquircleTile) 0.86f else 1.0f
        if (showSquircleTile) {
            drawRoundRect(
                color = bgColor,
                topLeft = Offset(ox, oy),
                size = Size(108f * sc, 108f * sc),
                cornerRadius = CornerRadius(26f * sc, 26f * sc)
            )
            // Crisp hairline border on dark or light surfaces
            val borderColor = if (bgColor == Color.White) {
                Color(0x1F0F171E)
            } else {
                Color(0x1AFFFFFF)
            }
            drawRoundRect(
                color = borderColor,
                topLeft = Offset(ox + 0.5f * sc, oy + 0.5f * sc),
                size = Size(107f * sc, 107f * sc),
                cornerRadius = CornerRadius(25.5f * sc, 25.5f * sc),
                style = Stroke(width = 1f * sc)
            )
        }

        fun x(v: Float) = ox + ((v - 54f) * artScale + 54f) * sc
        fun y(v: Float) = oy + ((v - 54f) * artScale + 54f) * sc
        val strokeW = 5.3f * artScale * sc

        // PHASE 1: Pure intact Material envelope (45° geometric folds, no red slash)
        drawRoundRect(
            color = envelopeColor,
            topLeft = Offset(x(20.65f), y(29.65f)),
            size = Size(66.6f * artScale * sc, 48.6f * artScale * sc),
            cornerRadius = CornerRadius(3.8f * artScale * sc, 3.8f * artScale * sc),
            style = Stroke(width = strokeW, join = StrokeJoin.Round)
        )
        drawLine(
            color = envelopeColor,
            start = Offset(x(20.65f), y(78.15f)),
            end = Offset(x(44.4f), y(54.4f)),
            strokeWidth = strokeW,
            cap = StrokeCap.Butt
        )
        drawLine(
            color = envelopeColor,
            start = Offset(x(87.25f), y(78.15f)),
            end = Offset(x(63.5f), y(54.4f)),
            strokeWidth = strokeW,
            cap = StrokeCap.Butt
        )
        val upperFlap = Path().apply {
            moveTo(x(20.65f), y(30.65f))
            lineTo(x(54.0f), y(64.0f))
            lineTo(x(87.25f), y(30.65f))
        }
        drawPath(
            path = upperFlap,
            color = envelopeColor,
            style = Stroke(width = strokeW, cap = StrokeCap.Butt, join = StrokeJoin.Miter)
        )

        // PHASE 2A: Upper-left corner + top-left flap arm ignite + left inward chevron '>'
        val clampedAccent = accentProgress.coerceIn(0f, 1f)
        if (clampedAccent > 0.001f) {
            val accStroke = 5.45f * artScale * sc
            val ulCorner = Path().apply {
                moveTo(x(20.65f), y(43.0f))
                lineTo(x(20.65f), y(33.45f))
                arcTo(
                    rect = Rect(x(20.65f), y(29.65f), x(28.25f), y(37.25f)),
                    startAngleDegrees = 180f,
                    sweepAngleDegrees = 90f,
                    forceMoveTo = false
                )
                lineTo(x(66.0f), y(29.65f))
            }
            drawPath(
                path = ulCorner,
                color = leftAccentColor.copy(alpha = clampedAccent),
                style = Stroke(width = accStroke, cap = StrokeCap.Butt, join = StrokeJoin.Round)
            )
            drawLine(
                color = leftAccentColor.copy(alpha = clampedAccent),
                start = Offset(x(20.65f), y(30.65f)),
                end = Offset(x(51.5f), y(61.5f)),
                strokeWidth = accStroke,
                cap = StrokeCap.Butt
            )
            // Matte 45° diagonal wall cutout framing the left inward chevron
            val leftWallKnockout = Path().apply {
                moveTo(x(16.0f), y(35.4f))
                lineTo(x(23.8f), y(43.2f))
                lineTo(x(23.8f), y(64.8f))
                lineTo(x(16.0f), y(72.6f))
                close()
            }
            drawPath(path = leftWallKnockout, color = bgColor.copy(alpha = clampedAccent))

            val chevron = Path().apply {
                moveTo(x(18.0f), y(40.3f))
                lineTo(x(31.75f), y(54.0f))
                lineTo(x(18.0f), y(67.7f))
                lineTo(x(18.0f), y(60.4f))
                lineTo(x(24.4f), y(54.0f))
                lineTo(x(18.0f), y(47.6f))
                close()
            }
            drawPath(path = chevron, color = leftAccentColor.copy(alpha = clampedAccent))
        }

        // PHASE 2B: Matte Knockout Gap + Razor-Sharp Diagonal Slash sweeping top-right -> bottom-left
        val clampedSlash = slashProgress.coerceIn(0f, 1f)
        if (clampedSlash > 0.001f) {
            val sweepBottom = oy + (108f * clampedSlash) * sc
            clipRect(left = ox, top = oy, right = ox + 108f * sc, bottom = sweepBottom) {
                val slashKnockout = Path().apply {
                    moveTo(x(67.15f), y(14.5f))
                    lineTo(x(78.45f), y(14.5f))
                    lineTo(x(40.75f), y(93.5f))
                    lineTo(x(29.45f), y(93.5f))
                    close()
                }
                drawPath(path = slashKnockout, color = bgColor)

                val slashBar = Path().apply {
                    moveTo(x(69.8f), y(16.24f))
                    lineTo(x(75.8f), y(16.24f))
                    lineTo(x(38.1f), y(91.65f))
                    lineTo(x(32.1f), y(91.65f))
                    close()
                }
                drawPath(path = slashBar, color = slashColor)
            }
        }
    }
}
