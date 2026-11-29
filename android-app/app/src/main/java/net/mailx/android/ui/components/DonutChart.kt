package net.mailx.android.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.*
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.core.uniffi.DailyTelemetryPoint
import net.mailx.android.core.uniffi.uniffiActivityRingSegments
import net.mailx.android.ui.theme.LocalMailxSemanticColors

enum class RelayChartMode { CURVE, BARS }

/** Interactive 7-day Relay Analytics canvas supporting Dual-Area Cubic Bézier Spline and Paired Bars. */
@Composable
fun RelayAnalyticsChart(
    points: List<DailyTelemetryPoint>,
    mode: RelayChartMode,
    selectedIndex: Int?,
    onSelectIndex: (Int?) -> Unit,
    modifier: Modifier = Modifier
) {
    val semantic = LocalMailxSemanticColors.current
    val scheme = MaterialTheme.colorScheme
    val fwdColor = semantic.forwarded
    val blkColor = scheme.error
    val gridColor = scheme.outlineVariant.copy(alpha = 0.55f)
    val surfaceColor = scheme.surfaceContainerLow
    val maxVal = points.maxOfOrNull { maxOf(it.forwards, it.blocks, 1L) }?.coerceAtLeast(1L) ?: 1L
    val activeIdx = selectedIndex?.coerceIn(0, (points.size - 1).coerceAtLeast(0))

    Column(modifier = modifier.fillMaxWidth()) {
        Box(
            modifier = Modifier.fillMaxWidth().height(148.dp)
                .pointerInput(points.size) {
                    if (points.isEmpty()) return@pointerInput
                    detectTapGestures { off ->
                        val idx = (off.x / (size.width.toFloat() / points.size.coerceAtLeast(1))).toInt().coerceIn(0, points.lastIndex)
                        onSelectIndex(if (activeIdx == idx) null else idx)
                    }
                }
                .pointerInput(points.size) {
                    if (points.isEmpty()) return@pointerInput
                    detectHorizontalDragGestures { ch, _ ->
                        onSelectIndex((ch.position.x / (size.width.toFloat() / points.size.coerceAtLeast(1))).toInt().coerceIn(0, points.lastIndex))
                    }
                }
        ) {
            Canvas(Modifier.fillMaxSize()) {
                val padTop = 14.dp.toPx(); val padBottom = 10.dp.toPx(); val padX = 12.dp.toPx()
                val plotW = (size.width - padX * 2).coerceAtLeast(1f)
                val plotH = (size.height - padTop - padBottom).coerceAtLeast(1f)
                val baseY = padTop + plotH

                for (i in 0..2) {
                    val y = padTop + plotH * i / 2f
                    drawLine(gridColor, Offset(padX, y), Offset(padX + plotW, y), 0.75.dp.toPx())
                }
                if (points.isEmpty()) return@Canvas

                val count = points.size
                val slotW = plotW / count.coerceAtLeast(1)
                if (mode == RelayChartMode.CURVE) {
                    fun coords(sel: (DailyTelemetryPoint) -> Long) = points.mapIndexed { idx, pt ->
                        val x = if (count == 1) padX + plotW / 2f else padX + plotW * idx / (count - 1).toFloat()
                        Offset(x, baseY - (sel(pt).toFloat() / maxVal.toFloat()) * plotH)
                    }
                    fun smooth(cs: List<Offset>) = Path().apply {
                        if (cs.isEmpty()) return@apply
                        moveTo(cs.first().x, cs.first().y)
                        for (i in 0 until cs.lastIndex) {
                            val cx = (cs[i].x + cs[i + 1].x) / 2f
                            cubicTo(cx, cs[i].y, cx, cs[i + 1].y, cs[i + 1].x, cs[i + 1].y)
                        }
                    }
                    fun drawSeries(cs: List<Offset>, color: Color, fillAlpha: Float, strokeW: Dp, dashed: Boolean) {
                        val line = smooth(cs)
                        val fill = Path().apply { addPath(line); lineTo(cs.last().x, baseY); lineTo(cs.first().x, baseY); close() }
                        drawPath(fill, Brush.verticalGradient(listOf(color.copy(alpha = fillAlpha), color.copy(alpha = 0.01f)), padTop, baseY))
                        drawPath(line, color, style = Stroke(strokeW.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round, pathEffect = if (dashed) PathEffect.dashPathEffect(floatArrayOf(10f, 6f), 0f) else null))
                    }
                    val fwdCoords = coords { it.forwards }
                    val blkCoords = coords { it.blocks }
                    drawSeries(fwdCoords, fwdColor, 0.24f, 2.25.dp, false)
                    drawSeries(blkCoords, blkColor, 0.16f, 1.85.dp, true)

                    if (activeIdx != null) {
                        val f = fwdCoords[activeIdx]; val b = blkCoords[activeIdx]
                        drawLine(scheme.outline.copy(alpha = 0.65f), Offset(f.x, padTop), Offset(f.x, baseY), 1.dp.toPx())
                        drawCircle(surfaceColor, 5.5.dp.toPx(), f); drawCircle(fwdColor, 3.8.dp.toPx(), f)
                        drawCircle(surfaceColor, 5.dp.toPx(), b); drawCircle(blkColor, 3.2.dp.toPx(), b)
                    } else fwdCoords.forEach { drawCircle(fwdColor, 2.4.dp.toPx(), it) }
                } else {
                    val barW = (slotW * 0.24f).coerceIn(5.dp.toPx(), 12.dp.toPx())
                    val gap = 3.dp.toPx(); val corner = CornerRadius(4.dp.toPx(), 4.dp.toPx())
                    points.forEachIndexed { idx, pt ->
                        val cx = padX + slotW * idx + slotW / 2f
                        val alpha = if (activeIdx != null && activeIdx != idx) 0.35f else 1f
                        if (activeIdx == idx) drawRoundRect(scheme.surfaceContainerHigh.copy(alpha = 0.65f), Offset(padX + slotW * idx + 2.dp.toPx(), padTop), Size(slotW - 4.dp.toPx(), plotH), CornerRadius(8.dp.toPx(), 8.dp.toPx()))
                        val fwdH = ((pt.forwards.toFloat() / maxVal.toFloat()) * plotH).coerceAtLeast(if (pt.forwards > 0) 4.dp.toPx() else 2.dp.toPx())
                        drawRoundRect(fwdColor.copy(alpha = alpha), Offset(cx - gap / 2f - barW, baseY - fwdH), Size(barW, fwdH), corner)
                        val blkH = ((pt.blocks.toFloat() / maxVal.toFloat()) * plotH).coerceAtLeast(if (pt.blocks > 0) 4.dp.toPx() else 2.dp.toPx())
                        drawRoundRect(blkColor.copy(alpha = alpha), Offset(cx + gap / 2f, baseY - blkH), Size(barW, blkH), corner)
                    }
                }
            }
        }
        Spacer(Modifier.height(4.dp))
        if (points.isNotEmpty()) {
            Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), horizontalArrangement = Arrangement.SpaceBetween) {
                points.forEachIndexed { idx, pt ->
                    val sel = activeIdx == idx
                    Text(pt.label, fontSize = 12.sp, fontFamily = FontFamily.Monospace, fontWeight = if (sel) FontWeight.Bold else FontWeight.Normal, color = if (sel) scheme.onSurface else scheme.onSurfaceVariant)
                }
            }
        }
    }
}

@Composable
private fun segmentColor(kind: String, enabled: Boolean): Color {
    val semantic = LocalMailxSemanticColors.current
    val scheme = MaterialTheme.colorScheme
    return when (kind) {
        "forwards" -> if (enabled) semantic.forwarded else scheme.outline
        "replies" -> if (enabled) semantic.relay else scheme.outlineVariant
        "sends" -> if (enabled) scheme.secondary else scheme.outlineVariant
        else -> if (enabled) scheme.error else scheme.outlineVariant
    }
}

@Composable
fun MailxActivityRing(
    forwards: Int,
    replies: Int,
    sends: Int,
    blocks: Int,
    enabled: Boolean,
    size: Dp = 40.dp,
    strokeWidth: Dp = 4.dp,
    showCenterText: Boolean = true,
    centerSubtitle: String? = null
) {
    val scheme = MaterialTheme.colorScheme
    val totalReal = forwards + replies + sends + blocks
    val segments = remember(forwards, replies, sends, blocks) { uniffiActivityRingSegments(forwards, replies, sends, blocks) }
    val colored = segments.map { it to segmentColor(it.kind, enabled) }
    val trackColor = if (totalReal == 0) segmentColor("forwards", enabled).copy(alpha = 0.35f) else scheme.surfaceContainerHighest

    Box(Modifier.size(size), contentAlignment = Alignment.Center) {
        Canvas(Modifier.fillMaxSize().padding(strokeWidth / 2)) {
            val strokePx = strokeWidth.toPx()
            val arcSize = Size(this.size.width, this.size.height)
            drawArc(trackColor, 0f, 360f, false, Offset.Zero, arcSize, style = Stroke(strokePx, cap = StrokeCap.Round))
            val cap = if (colored.size == 1) StrokeCap.Round else StrokeCap.Butt
            colored.forEach { (seg, color) ->
                drawArc(color, seg.startAngle, seg.sweepAngle, false, Offset.Zero, arcSize, style = Stroke(strokePx, cap = cap))
            }
        }
        if (showCenterText) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(if (totalReal > 999) "999+" else totalReal.toString(), fontSize = if (size >= 64.dp) 18.sp else 12.sp, fontWeight = FontWeight.Bold, color = if (enabled) scheme.onSurface else scheme.onSurfaceVariant)
                if (centerSubtitle != null && size >= 64.dp) Text(centerSubtitle, fontSize = 12.sp, color = scheme.onSurfaceVariant)
            }
        }
    }
}

@Composable
fun MailxTelemetryBar(forwards: Int, replies: Int, sends: Int, blocks: Int, modifier: Modifier = Modifier) {
    val segments = remember(forwards, replies, sends, blocks) { uniffiActivityRingSegments(forwards, replies, sends, blocks) }
    Row(
        modifier = modifier.fillMaxWidth().height(6.dp).clip(RoundedCornerShape(3.dp)).background(MaterialTheme.colorScheme.surfaceContainerHighest),
        horizontalArrangement = Arrangement.spacedBy(2.dp)
    ) {
        segments.forEach { seg ->
            Box(Modifier.weight(seg.weight.coerceAtLeast(0.01f)).fillMaxHeight().background(segmentColor(seg.kind, true)))
        }
    }
}

@Composable
fun LegendDot(color: Color, label: String, value: String? = null) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
        Box(Modifier.size(7.dp).clip(CircleShape).background(color))
        Text(if (value != null) "$label $value" else label, fontSize = 12.sp, fontFamily = if (value != null) FontFamily.Monospace else FontFamily.Default, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}
