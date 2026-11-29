package dev.nythe.app.ui.components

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
import dev.nythe.app.core.uniffi.*
import dev.nythe.app.ui.theme.LocalNytheSemanticColors

enum class RelayChartMode { CURVE, BARS }

/** Interactive 7-day Relay Analytics canvas driven by Rust spline & bar geometry (`uniffiRelayChartLayout`). */
@Composable
fun RelayAnalyticsChart(
    points: List<DailyTelemetryPoint>,
    mode: RelayChartMode,
    selectedIndex: Int?,
    onSelectIndex: (Int?) -> Unit,
    modifier: Modifier = Modifier
) {
    val semantic = LocalNytheSemanticColors.current
    val scheme = MaterialTheme.colorScheme
    val layout = remember(points) { uniffiRelayChartLayout(points) }
    val count = layout.pointCount
    val activeIdx = selectedIndex?.takeIf { count > 0u }?.coerceIn(0, count.toInt() - 1)

    Column(modifier = modifier.fillMaxWidth()) {
        Box(
            modifier = Modifier.fillMaxWidth().height(148.dp)
                .pointerInput(count) {
                    if (count == 0u) return@pointerInput
                    detectTapGestures { off ->
                        uniffiChartHitIndex(off.x, size.width.toFloat(), count)?.toInt()?.let { idx ->
                            onSelectIndex(if (activeIdx == idx) null else idx)
                        }
                    }
                }
                .pointerInput(count) {
                    if (count == 0u) return@pointerInput
                    detectHorizontalDragGestures { ch, _ ->
                        uniffiChartHitIndex(ch.position.x, size.width.toFloat(), count)?.toInt()?.let(onSelectIndex)
                    }
                }
        ) {
            Canvas(Modifier.fillMaxSize()) {
                val padTop = 14.dp.toPx(); val padBottom = 10.dp.toPx(); val padX = 12.dp.toPx()
                val plotW = (size.width - padX * 2).coerceAtLeast(1f)
                val plotH = (size.height - padTop - padBottom).coerceAtLeast(1f)
                val baseY = padTop + plotH
                fun px(nx: Float) = padX + nx * plotW
                fun py(ny: Float) = padTop + ny * plotH

                for (i in 0..2) {
                    val y = padTop + plotH * i / 2f
                    drawLine(scheme.outlineVariant.copy(alpha = 0.55f), Offset(padX, y), Offset(padX + plotW, y), 0.75.dp.toPx())
                }
                if (count == 0u) return@Canvas

                if (mode == RelayChartMode.CURVE) {
                    fun drawSeries(pts: List<ChartNormPointRecord>, segs: List<ChartBezierSegmentRecord>, color: Color, fillAlpha: Float, strokeW: Dp, dashed: Boolean) {
                        if (pts.isEmpty()) return
                        val line = Path().apply {
                            moveTo(px(pts.first().x), py(pts.first().y))
                            segs.forEach { s -> cubicTo(px(s.c1x), py(s.c1y), px(s.c2x), py(s.c2y), px(s.x), py(s.y)) }
                        }
                        val fill = Path().apply { addPath(line); lineTo(px(pts.last().x), baseY); lineTo(px(pts.first().x), baseY); close() }
                        drawPath(fill, Brush.verticalGradient(listOf(color.copy(alpha = fillAlpha), color.copy(alpha = 0.01f)), padTop, baseY))
                        drawPath(line, color, style = Stroke(strokeW.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round, pathEffect = if (dashed) PathEffect.dashPathEffect(floatArrayOf(10f, 6f), 0f) else null))
                    }
                    drawSeries(layout.fwdPoints, layout.fwdSegments, semantic.forwarded, 0.24f, 2.25.dp, false)
                    drawSeries(layout.blkPoints, layout.blkSegments, scheme.error, 0.16f, 1.85.dp, true)

                    if (activeIdx != null) {
                        val fp = layout.fwdPoints[activeIdx]; val bp = layout.blkPoints[activeIdx]
                        val f = Offset(px(fp.x), py(fp.y)); val b = Offset(px(bp.x), py(bp.y))
                        drawLine(scheme.outline.copy(alpha = 0.65f), Offset(f.x, padTop), Offset(f.x, baseY), 1.dp.toPx())
                        drawCircle(scheme.surfaceContainerLow, 5.5.dp.toPx(), f); drawCircle(semantic.forwarded, 3.8.dp.toPx(), f)
                        drawCircle(scheme.surfaceContainerLow, 5.dp.toPx(), b); drawCircle(scheme.error, 3.2.dp.toPx(), b)
                    } else {
                        layout.fwdPoints.forEach { drawCircle(semantic.forwarded, 2.4.dp.toPx(), Offset(px(it.x), py(it.y))) }
                    }
                } else {
                    val slotPx = plotW / count.toInt().coerceAtLeast(1)
                    val barW = (slotPx * 0.24f).coerceIn(5.dp.toPx(), 12.dp.toPx())
                    val gap = 3.dp.toPx(); val corner = CornerRadius(4.dp.toPx(), 4.dp.toPx())
                    layout.barSlots.forEach { slot ->
                        val idx = slot.dayIndex.toInt()
                        val cx = px(slot.centerXNorm)
                        val alpha = if (activeIdx != null && activeIdx != idx) 0.35f else 1f
                        if (activeIdx == idx) {
                            drawRoundRect(scheme.surfaceContainerHigh.copy(alpha = 0.65f), Offset(px(slot.slotLeftNorm) + 2.dp.toPx(), padTop), Size(slot.slotWidthNorm * plotW - 4.dp.toPx(), plotH), CornerRadius(8.dp.toPx(), 8.dp.toPx()))
                        }
                        val fwdH = (slot.fwdHeightNorm * plotH).coerceAtLeast(if (slot.fwdPositive) 4.dp.toPx() else 2.dp.toPx())
                        val blkH = (slot.blkHeightNorm * plotH).coerceAtLeast(if (slot.blkPositive) 4.dp.toPx() else 2.dp.toPx())
                        drawRoundRect(semantic.forwarded.copy(alpha = alpha), Offset(cx - gap / 2f - barW, baseY - fwdH), Size(barW, fwdH), corner)
                        drawRoundRect(scheme.error.copy(alpha = alpha), Offset(cx + gap / 2f, baseY - blkH), Size(barW, blkH), corner)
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
    val semantic = LocalNytheSemanticColors.current
    val scheme = MaterialTheme.colorScheme
    return when (kind) {
        "forwards" -> if (enabled) semantic.forwarded else scheme.outline
        "replies" -> if (enabled) semantic.relay else scheme.outlineVariant
        "sends" -> if (enabled) scheme.secondary else scheme.outlineVariant
        else -> if (enabled) scheme.error else scheme.outlineVariant
    }
}

@Composable
fun NytheActivityRing(
    forwards: Int, replies: Int, sends: Int, blocks: Int, enabled: Boolean,
    size: Dp = 40.dp, strokeWidth: Dp = 4.dp, showCenterText: Boolean = true, centerSubtitle: String? = null
) {
    val scheme = MaterialTheme.colorScheme
    val totalReal = forwards + replies + sends + blocks
    val segments = remember(forwards, replies, sends, blocks) { uniffiActivityRingSegments(forwards, replies, sends, blocks) }
    val colored = segments.map { it to segmentColor(it.kind, enabled) }
    val trackColor = if (totalReal == 0) segmentColor("forwards", enabled).copy(alpha = 0.35f) else scheme.surfaceContainerHighest
    Box(Modifier.size(size), contentAlignment = Alignment.Center) {
        Canvas(Modifier.fillMaxSize().padding(strokeWidth / 2)) {
            val strokePx = strokeWidth.toPx(); val arcSize = Size(this.size.width, this.size.height)
            drawArc(trackColor, 0f, 360f, false, Offset.Zero, arcSize, style = Stroke(strokePx, cap = StrokeCap.Round))
            val cap = if (colored.size == 1) StrokeCap.Round else StrokeCap.Butt
            colored.forEach { (seg, color) -> drawArc(color, seg.startAngle, seg.sweepAngle, false, Offset.Zero, arcSize, style = Stroke(strokePx, cap = cap)) }
        }
        if (showCenterText) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(uniffiFormatActivityRingTotal(totalReal), fontSize = if (size >= 64.dp) 18.sp else 12.sp, fontWeight = FontWeight.Bold, color = if (enabled) scheme.onSurface else scheme.onSurfaceVariant)
                if (centerSubtitle != null && size >= 64.dp) Text(centerSubtitle, fontSize = 12.sp, color = scheme.onSurfaceVariant)
            }
        }
    }
}

@Composable
fun NytheTelemetryBar(forwards: Int, replies: Int, sends: Int, blocks: Int, modifier: Modifier = Modifier) {
    val segments = remember(forwards, replies, sends, blocks) { uniffiActivityRingSegments(forwards, replies, sends, blocks) }
    Row(modifier.fillMaxWidth().height(6.dp).clip(RoundedCornerShape(3.dp)).background(MaterialTheme.colorScheme.surfaceContainerHighest), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
        segments.forEach { seg -> Box(Modifier.weight(seg.weight.coerceAtLeast(0.01f)).fillMaxHeight().background(segmentColor(seg.kind, true))) }
    }
}


