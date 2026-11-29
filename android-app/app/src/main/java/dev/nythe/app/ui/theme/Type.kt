package dev.nythe.app.ui.theme

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.uniffi.TypographyRoleRecord
import dev.nythe.app.core.uniffi.uniffiShapeRadiusTokens
import dev.nythe.app.core.uniffi.uniffiTypographyScale

private val shapeTokens by lazy { uniffiShapeRadiusTokens() }
private val typeTokens by lazy { uniffiTypographyScale().associateBy { it.role } }

private fun TypographyRoleRecord.toStyle() = TextStyle(
    fontFamily = if (monospace) FontFamily.Monospace else FontFamily.Default,
    fontWeight = FontWeight(weight.toInt()),
    fontSize = fontSizeSp.sp,
    lineHeight = lineHeightSp.sp,
    letterSpacing = letterSpacingSp.sp,
    fontFeatureSettings = if (tabularNums) "tnum" else null
)

private fun role(name: String): TextStyle = typeTokens.getValue(name).toStyle()

val NytheShapes: Shapes by lazy {
    Shapes(
        extraSmall = RoundedCornerShape(shapeTokens.extraSmallDp.toInt().dp),
        small = RoundedCornerShape(shapeTokens.smallDp.toInt().dp),
        medium = RoundedCornerShape(shapeTokens.mediumDp.toInt().dp),
        large = RoundedCornerShape(shapeTokens.largeDp.toInt().dp),
        extraLarge = RoundedCornerShape(shapeTokens.extraLargeDp.toInt().dp)
    )
}

val NytheAddressStyle: TextStyle by lazy { role("address") }
val NytheMonoCounterStyle: TextStyle by lazy { role("monoCounter") }

val NytheTypography: Typography by lazy {
    Typography(
        displayLarge = role("displayLarge"), displayMedium = role("displayMedium"), displaySmall = role("displaySmall"),
        headlineLarge = role("headlineLarge"), headlineMedium = role("headlineMedium"), headlineSmall = role("headlineSmall"),
        titleLarge = role("titleLarge"), titleMedium = role("titleMedium"), titleSmall = role("titleSmall"),
        bodyLarge = role("bodyLarge"), bodyMedium = role("bodyMedium"), bodySmall = role("bodySmall"),
        labelLarge = role("labelLarge"), labelMedium = role("labelMedium"), labelSmall = role("labelSmall")
    )
}
