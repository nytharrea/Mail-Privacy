package net.mailx.android.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.core.uniffi.DailyTelemetryPoint
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import kotlin.math.roundToInt

enum class RelayChartMode { CURVE, BARS }

/**
 * Interactive 7-day Relay Analytics canvas supporting both Dual-Area Cubic Bézier
 * Spline (`CURVE`) and Side-by-Side Paired Bars (`BARS`) with tap/drag day scrub.
 */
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
            modifier = Modifier
                .fillMaxWidth()
                .height(148.dp)
                .pointerInput(points.size) {
                    if (points.isEmpty()) return@pointerInput
                    detectTapGestures { offset ->
                        val step = size.width.toFloat() / points.size.coerceAtLeast(1)
                        val idx = (offset.x / step).toInt().coerceIn(0, points.lastIndex)
                        onSelectIndex(if (activeIdx == idx) null else idx)
                    }
                }
                .pointerInput(points.size) {
                    if (points.isEmpty()) return@pointerInput
                    detectHorizontalDragGestures { change, _ ->
                        val step = size.width.toFloat() / points.size.coerceAtLeast(1)
                        val idx = (change.position.x / step).toInt().coerceIn(0, points.lastIndex)
                        onSelectIndex(idx)
                    }
                }
        ) {
            Canvas(modifier = Modifier.fillMaxSize()) {
                val padTop = 14.dp.toPx()
                val padBottom = 10.dp.toPx()
                val padX = 12.dp.toPx()
                val plotW = (size.width - padX * 2).coerceAtLeast(1f)
                val plotH = (size.height - padTop - padBottom).coerceAtLeast(1f)
                val baselineY = padTop + plotH

                // 3 subtle horizontal grid hairlines
                for (i in 0..2) {
                    val y = padTop + (plotH * i / 2f)
                    drawLine(
                        color = gridColor,
                        start = Offset(padX, y),
                        end = Offset(padX + plotW, y),
                        strokeWidth = 0.75.dp.toPx()
                    )
                }

                if (points.isEmpty()) return@Canvas

                val count = points.size
                val slotW = plotW / count.coerceAtLeast(1)

                if (mode == RelayChartMode.CURVE) {
                    val fwdCoords = points.mapIndexed { idx, pt ->
                        val x = if (count == 1) padX + plotW / 2f else padX + (plotW * idx / (count - 1).toFloat())
                        val y = baselineY - (pt.forwards.toFloat() / maxVal.toFloat()) * plotH
                        Offset(x, y)
                    }
                    val blkCoords = points.mapIndexed { idx, pt ->
                        val x = if (count == 1) padX + plotW / 2f else padX + (plotW * idx / (count - 1).toFloat())
                        val y = baselineY - (pt.blocks.toFloat() / maxVal.toFloat()) * plotH
                        Offset(x, y)
                    }

                    fun buildSmoothPath(coords: List<Offset>): Path {
                        val path = Path()
                        if (coords.isEmpty()) return path
                        path.moveTo(coords.first().x, coords.first().y)
                        for (i in 0 until coords.lastIndex) {
                            val p0 = coords[i]
                            val p1 = coords[i + 1]
                            val cx = (p0.x + p1.x) / 2f
                            path.cubicTo(cx, p0.y, cx, p1.y, p1.x, p1.y)
                        }
                        return path
                    }

                    val fwdLine = buildSmoothPath(fwdCoords)
                    val fwdFill = Path().apply {
                        addPath(fwdLine)
                        lineTo(fwdCoords.last().x, baselineY)
                        lineTo(fwdCoords.first().x, baselineY)
                        close()
                    }
                    drawPath(
                        path = fwdFill,
                        brush = Brush.verticalGradient(
                            colors = listOf(fwdColor.copy(alpha = 0.24f), fwdColor.copy(alpha = 0.01f)),
                            startY = padTop,
                            endY = baselineY
                        )
                    )
                    drawPath(
                        path = fwdLine,
                        color = fwdColor,
                        style = Stroke(
                            width = 2.25.dp.toPx(),
                            cap = StrokeCap.Round,
                            join = StrokeJoin.Round
                        )
                    )

                    val blkLine = buildSmoothPath(blkCoords)
                    val blkFill = Path().apply {
                        addPath(blkLine)
                        lineTo(blkCoords.last().x, baselineY)
                        lineTo(blkCoords.first().x, baselineY)
                        close()
                    }
                    drawPath(
                        path = blkFill,
                        brush = Brush.verticalGradient(
                            colors = listOf(blkColor.copy(alpha = 0.16f), blkColor.copy(alpha = 0.01f)),
                            startY = padTop,
                            endY = baselineY
                        )
                    )
                    drawPath(
                        path = blkLine,
                        color = blkColor,
                        style = Stroke(
                            width = 1.85.dp.toPx(),
                            cap = StrokeCap.Round,
                            join = StrokeJoin.Round,
                            pathEffect = PathEffect.dashPathEffect(floatArrayOf(10f, 6f), 0f)
                        )
                    )

                    // Active crosshair and focus nodes
                    if (activeIdx != null) {
                        val f = fwdCoords[activeIdx]
                        val b = blkCoords[activeIdx]
                        drawLine(
                            color = scheme.outline.copy(alpha = 0.65f),
                            start = Offset(f.x, padTop),
                            end = Offset(f.x, baselineY),
                            strokeWidth = 1.dp.toPx()
                        )
                        drawCircle(color = surfaceColor, radius = 5.5.dp.toPx(), center = f)
                        drawCircle(color = fwdColor, radius = 3.8.dp.toPx(), center = f)
                        drawCircle(color = surfaceColor, radius = 5.dp.toPx(), center = b)
                        drawCircle(color = blkColor, radius = 3.2.dp.toPx(), center = b)
                    } else {
                        fwdCoords.forEach { pt ->
                            drawCircle(color = fwdColor, radius = 2.4.dp.toPx(), center = pt)
                        }
                    }
                } else {
                    // Side-by-side paired bars (zero stacked overlap!)
                    val barW = (slotW * 0.24f).coerceIn(5.dp.toPx(), 12.dp.toPx())
                    val pairGap = 3.dp.toPx()
                    val corner = CornerRadius(4.dp.toPx(), 4.dp.toPx())

                    points.forEachIndexed { idx, pt ->
                        val centerX = padX + slotW * idx + slotW / 2f
                        val dimmed = activeIdx != null && activeIdx != idx
                        val alphaMul = if (dimmed) 0.35f else 1f

                        if (activeIdx == idx) {
                            drawRoundRect(
                                color = scheme.surfaceContainerHigh.copy(alpha = 0.65f),
                                topLeft = Offset(padX + slotW * idx + 2.dp.toPx(), padTop),
                                size = Size(slotW - 4.dp.toPx(), plotH),
                                cornerRadius = CornerRadius(8.dp.toPx(), 8.dp.toPx())
                            )
                        }

                        val fwdH = ((pt.forwards.toFloat() / maxVal.toFloat()) * plotH)
                            .coerceAtLeast(if (pt.forwards > 0) 4.dp.toPx() else 2.dp.toPx())
                        drawRoundRect(
                            color = fwdColor.copy(alpha = alphaMul),
                            topLeft = Offset(centerX - pairGap / 2f - barW, baselineY - fwdH),
                            size = Size(barW, fwdH),
                            cornerRadius = corner
                        )

                        val blkH = ((pt.blocks.toFloat() / maxVal.toFloat()) * plotH)
                            .coerceAtLeast(if (pt.blocks > 0) 4.dp.toPx() else 2.dp.toPx())
                        drawRoundRect(
                            color = blkColor.copy(alpha = alphaMul),
                            topLeft = Offset(centerX + pairGap / 2f, baselineY - blkH),
                            size = Size(barW, blkH),
                            cornerRadius = corner
                        )
                    }
                }
            }
        }

        Spacer(modifier = Modifier.height(4.dp))

        // Day labels row (strictly >= 12.sp)
        if (points.isNotEmpty()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 4.dp),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                points.forEachIndexed { idx, pt ->
                    val isSelected = activeIdx == idx
                    Text(
                        text = pt.label,
                        fontSize = 12.sp,
                        fontFamily = FontFamily.Monospace,
                        fontWeight = if (isSelected) FontWeight.Bold else FontWeight.Normal,
                        color = if (isSelected) scheme.onSurface else scheme.onSurfaceVariant
                    )
                }
            }
        }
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
    val semantic = LocalMailxSemanticColors.current
    val scheme = MaterialTheme.colorScheme
    val cForward = if (enabled) semantic.forwarded else scheme.outline
    val cReply = if (enabled) semantic.relay else scheme.outlineVariant
    val cSend = if (enabled) scheme.secondary else scheme.outlineVariant
    val cBlock = if (enabled) scheme.error else scheme.outlineVariant
    val trackColor = scheme.surfaceContainerHighest

    val totalReal = forwards + replies + sends + blocks
    val sections = buildList {
        if (forwards > 0) add(forwards.toFloat() to cForward)
        if (replies > 0) add(replies.toFloat() to cReply)
        if (sends > 0) add(sends.toFloat() to cSend)
        if (blocks > 0) add(blocks.toFloat() to cBlock)
    }

    val cap = sections.sumOf { it.first.toDouble() }.toFloat().coerceAtLeast(1f)

    Box(
        modifier = Modifier.size(size),
        contentAlignment = Alignment.Center
    ) {
        Canvas(
            modifier = Modifier
                .fillMaxSize()
                .padding(strokeWidth / 2)
        ) {
            val strokePx = strokeWidth.toPx()
            val arcSize = Size(this.size.width, this.size.height)

            drawArc(
                color = if (totalReal == 0) cForward.copy(alpha = 0.35f) else trackColor,
                startAngle = 0f,
                sweepAngle = 360f,
                useCenter = false,
                topLeft = Offset.Zero,
                size = arcSize,
                style = Stroke(width = strokePx, cap = StrokeCap.Round)
            )

            if (sections.size == 1) {
                drawArc(
                    color = sections.first().second,
                    startAngle = -90f,
                    sweepAngle = 360f,
                    useCenter = false,
                    topLeft = Offset.Zero,
                    size = arcSize,
                    style = Stroke(width = strokePx, cap = StrokeCap.Round)
                )
            } else if (sections.size > 1) {
                var currentStartAngle = -90f
                sections.forEach { (amount, color) ->
                    val sweep = (amount / cap) * 360f
                    drawArc(
                        color = color,
                        startAngle = currentStartAngle,
                        sweepAngle = sweep.coerceAtLeast(10f),
                        useCenter = false,
                        topLeft = Offset.Zero,
                        size = arcSize,
                        style = Stroke(width = strokePx, cap = StrokeCap.Butt)
                    )
                    currentStartAngle += sweep
                }
            }
        }

        if (showCenterText) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    text = if (totalReal > 999) "999+" else totalReal.toString(),
                    fontSize = if (size >= 64.dp) 18.sp else 12.sp,
                    fontWeight = FontWeight.Bold,
                    color = if (enabled) scheme.onSurface else scheme.onSurfaceVariant
                )
                if (centerSubtitle != null && size >= 64.dp) {
                    Text(
                        text = centerSubtitle,
                        fontSize = 12.sp,
                        color = scheme.onSurfaceVariant
                    )
                }
            }
        }
    }
}

@Composable
fun MailxTelemetryBar(
    forwards: Int,
    replies: Int,
    sends: Int,
    blocks: Int,
    modifier: Modifier = Modifier
) {
    val semantic = LocalMailxSemanticColors.current
    val scheme = MaterialTheme.colorScheme
    val total = (forwards + replies + sends + blocks).coerceAtLeast(1)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .height(6.dp)
            .clip(RoundedCornerShape(3.dp))
            .background(scheme.surfaceContainerHighest),
        horizontalArrangement = Arrangement.spacedBy(2.dp)
    ) {
        if (forwards > 0) {
            Box(
                modifier = Modifier
                    .weight(forwards.toFloat() / total.toFloat())
                    .fillMaxHeight()
                    .background(semantic.forwarded)
            )
        }
        if (replies > 0) {
            Box(
                modifier = Modifier
                    .weight(replies.toFloat() / total.toFloat())
                    .fillMaxHeight()
                    .background(semantic.relay)
            )
        }
        if (sends > 0) {
            Box(
                modifier = Modifier
                    .weight(sends.toFloat() / total.toFloat())
                    .fillMaxHeight()
                    .background(scheme.secondary)
            )
        }
        if (blocks > 0) {
            Box(
                modifier = Modifier
                    .weight(blocks.toFloat() / total.toFloat())
                    .fillMaxHeight()
                    .background(scheme.error)
            )
        }
    }
}

@Composable
fun LegendDot(
    color: Color,
    label: String,
    value: String? = null
) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(5.dp)
    ) {
        Box(
            modifier = Modifier
                .size(7.dp)
                .clip(CircleShape)
                .background(color)
        )
        Text(
            text = if (value != null) "$label $value" else label,
            fontSize = 12.sp,
            fontFamily = if (value != null) FontFamily.Monospace else FontFamily.Default,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}
