package dev.nythe.app.ui.components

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
import dev.nythe.app.core.uniffi.Point2DRecord
import dev.nythe.app.core.uniffi.uniffiBrandEmblemGeometry
import dev.nythe.app.ui.theme.LocalNytheAppIcon
import dev.nythe.app.ui.theme.LocalNytheDarkTheme
import dev.nythe.app.ui.theme.NytheAppIcon

private val emblemGeo by lazy { uniffiBrandEmblemGeometry() }

@Composable
fun NytheBrandEmblem(
    modifier: Modifier = Modifier,
    size: Dp = 72.dp,
    appIcon: NytheAppIcon = LocalNytheAppIcon.current,
    useDarkTile: Boolean = true,
    showSquircleTile: Boolean = true,
    slashProgress: Float = 1f,
    accentProgress: Float = 1f
) {
    val darkPalette = useDarkTile || LocalNytheDarkTheme.current
    val bgColor = if (darkPalette) appIcon.darkBg else appIcon.lightBg
    val envelopeColor = if (darkPalette) appIcon.darkEnvelope else appIcon.lightEnvelope
    val leftAccentColor = if (darkPalette) appIcon.darkLeftAccent else appIcon.lightLeftAccent
    val slashColor = if (darkPalette) appIcon.darkSlash else appIcon.lightSlash
    val g = emblemGeo

    Canvas(modifier = modifier.size(size)) {
        val vp = g.viewportSize
        val half = vp / 2f
        val sc = this.size.minDimension / vp
        val ox = (this.size.width - vp * sc) / 2f
        val oy = (this.size.height - vp * sc) / 2f
        val artScale = if (showSquircleTile) g.tiledArtScale else 1f
        fun sx(v: Float) = ox + ((v - half) * artScale + half) * sc
        fun sy(v: Float) = oy + ((v - half) * artScale + half) * sc
        fun poly(pts: List<Point2DRecord>, close: Boolean = true) = Path().apply {
            pts.forEachIndexed { i, p -> if (i == 0) moveTo(sx(p.x), sy(p.y)) else lineTo(sx(p.x), sy(p.y)) }
            if (close) close()
        }

        if (showSquircleTile) {
            val r = g.squircleCornerRadius * sc
            drawRoundRect(bgColor, Offset(ox, oy), Size(vp * sc, vp * sc), CornerRadius(r, r))
            val border = Color((if (bgColor == Color.White) g.borderLightArgb else g.borderDarkArgb).toInt())
            drawRoundRect(border, Offset(ox + 0.5f * sc, oy + 0.5f * sc), Size((vp - 1f) * sc, (vp - 1f) * sc), CornerRadius((g.squircleCornerRadius - 0.5f) * sc, (g.squircleCornerRadius - 0.5f) * sc), style = Stroke(sc))
        }

        val strokeW = g.envelopeStrokeWidth * artScale * sc
        val envR = g.envelopeCornerRadius * artScale * sc
        drawRoundRect(envelopeColor, Offset(sx(g.envelopeX), sy(g.envelopeY)), Size(g.envelopeW * artScale * sc, g.envelopeH * artScale * sc), CornerRadius(envR, envR), style = Stroke(strokeW, join = StrokeJoin.Round))
        listOf(g.leftFold, g.rightFold).forEach { seg ->
            drawLine(envelopeColor, Offset(sx(seg.start.x), sy(seg.start.y)), Offset(sx(seg.end.x), sy(seg.end.y)), strokeW, StrokeCap.Butt)
        }
        drawPath(poly(g.upperFlap, close = false), envelopeColor, style = Stroke(strokeW, cap = StrokeCap.Butt, join = StrokeJoin.Miter))

        val acc = accentProgress.coerceIn(0f, 1f)
        if (acc > 0.001f) {
            val accStroke = g.accentStrokeWidth * artScale * sc
            val corner = Path().apply {
                moveTo(sx(g.ulCornerStart.x), sy(g.ulCornerStart.y))
                lineTo(sx(g.ulCornerPreArc.x), sy(g.ulCornerPreArc.y))
                arcTo(Rect(sx(g.ulCornerArcLeft), sy(g.ulCornerArcTop), sx(g.ulCornerArcRight), sy(g.ulCornerArcBottom)), 180f, 90f, false)
                lineTo(sx(g.ulCornerEnd.x), sy(g.ulCornerEnd.y))
            }
            drawPath(corner, leftAccentColor.copy(alpha = acc), style = Stroke(accStroke, cap = StrokeCap.Butt, join = StrokeJoin.Round))
            drawLine(leftAccentColor.copy(alpha = acc), Offset(sx(g.leftFlapAccent.start.x), sy(g.leftFlapAccent.start.y)), Offset(sx(g.leftFlapAccent.end.x), sy(g.leftFlapAccent.end.y)), accStroke, StrokeCap.Butt)
            drawPath(poly(g.leftWallKnockout), bgColor.copy(alpha = acc))
            drawPath(poly(g.inwardChevron), leftAccentColor.copy(alpha = acc))
        }

        val sl = slashProgress.coerceIn(0f, 1f)
        if (sl > 0.001f) {
            clipRect(ox, oy, ox + vp * sc, oy + (vp * sl) * sc) {
                drawPath(poly(g.slashKnockout), bgColor)
                drawPath(poly(g.slashBar), slashColor)
            }
        }
    }
}
