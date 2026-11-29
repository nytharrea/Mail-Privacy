package dev.nythe.app.ui.theme

import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class NytheIconsUnitTest {

    @Test
    fun nytheLineCoreSetHasAllFiftyOneIconsOnTwentyFourDpGrid() {
        val core = NytheIcons.coreFiftyOne
        assertEquals(51, core.size)
        for (icon in core) {
            assertEquals(24.dp, icon.defaultWidth)
            assertEquals(24.dp, icon.defaultHeight)
            assertEquals(24f, icon.viewportWidth, 0.01f)
            assertEquals(24f, icon.viewportHeight, 0.01f)
            assertTrue("${icon.name} should not be empty", icon.root.size > 0)
        }
    }

    @Test
    fun directionalIconsEnableAutoMirror() {
        val directional = listOf(
            NytheIcons.ArrowLeft,
            NytheIcons.ChevronRight,
            NytheIcons.Forward,
            NytheIcons.Reply,
            NytheIcons.Send,
            NytheIcons.LogOut
        )
        for (icon in directional) {
            assertTrue("${icon.name} must enable autoMirror", icon.autoMirror)
        }
    }
}
