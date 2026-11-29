package dev.nythe.app.ui.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.unit.dp
import dev.nythe.app.core.uniffi.IconVectorSpecRecord
import dev.nythe.app.core.uniffi.uniffiCoreFiftyOneIconKeys
import dev.nythe.app.core.uniffi.uniffiIconCatalog
import dev.nythe.app.core.uniffi.uniffiIconSpec
import java.util.concurrent.ConcurrentHashMap

object NytheIcons {
    private val specsByKey: Map<String, IconVectorSpecRecord> by lazy {
        uniffiIconCatalog().associateBy { it.key.lowercase() }
    }
    private val vectorCache = ConcurrentHashMap<String, ImageVector>()

    private fun buildVector(spec: IconVectorSpecRecord): ImageVector {
        val builder = ImageVector.Builder(spec.key, 24.dp, 24.dp, 24f, 24f, autoMirror = spec.autoMirror)
        spec.strokePaths.forEach { d ->
            builder.addPath(addPathNodes(d), fill = SolidColor(Color.Transparent), stroke = SolidColor(Color.Black), strokeLineWidth = spec.strokeWidth, strokeLineCap = StrokeCap.Round, strokeLineJoin = StrokeJoin.Round)
        }
        spec.fillPaths.forEach { d ->
            builder.addPath(addPathNodes(d), fill = SolidColor(Color.Black), stroke = null)
        }
        return builder.build()
    }

    fun byKey(key: String): ImageVector = vectorCache.computeIfAbsent(key.lowercase()) { k ->
        val spec = specsByKey[k] ?: uniffiIconSpec(key) ?: specsByKey.getValue("info")
        buildVector(spec)
    }

    private fun icon(key: String) = lazy { byKey(key) }

    val NytheMark by icon("NytheMark")
    val Add by icon("Add")
    val Alert by icon("Alert")
    val ArrowDown by icon("ArrowDown")
    val ArrowLeft by icon("ArrowLeft")
    val ArrowUp by icon("ArrowUp")
    val AtSign by icon("AtSign")
    val Ban by icon("Ban")
    val Bell by icon("Bell")
    val Bug by icon("Bug")
    val Check by icon("Check")
    val CheckBox by icon("CheckBox")
    val CheckCircle by icon("CheckCircle")
    val ChevronDown by icon("ChevronDown")
    val ChevronRight by icon("ChevronRight")
    val ChevronUp by icon("ChevronUp")
    val Clock by icon("Clock")
    val Close by icon("Close")
    val Contrast by icon("Contrast")
    val Copy by icon("Copy")
    val Device by icon("Device")
    val Dice by icon("Dice")
    val DoneAll by icon("DoneAll")
    val Download by icon("Download")
    val Edit by icon("Edit")
    val External by icon("External")
    val Eye by icon("Eye")
    val EyeOff by icon("EyeOff")
    val Filter by icon("Filter")
    val FilterOff by icon("FilterOff")
    val Forward by icon("Forward")
    val Globe by icon("Globe")
    val Inbox by icon("Inbox")
    val Info by icon("Info")
    val Key by icon("Key")
    val Lock by icon("Lock")
    val LogOut by icon("LogOut")
    val Mail by icon("Mail")
    val Megaphone by icon("Megaphone")
    val Moon by icon("Moon")
    val More by icon("More")
    val MotionOff by icon("MotionOff")
    val Notes by icon("Notes")
    val Overview by icon("Overview")
    val Palette by icon("Palette")
    val Paste by icon("Paste")
    val Pause by icon("Pause")
    val Pin by icon("Pin")
    val Play by icon("Play")
    val Pulse by icon("Pulse")
    val Refresh by icon("Refresh")
    val Reply by icon("Reply")
    val Scan by icon("Scan")
    val Science by icon("Science")
    val Search by icon("Search")
    val Send by icon("Send")
    val Server by icon("Server")
    val Settings by icon("Settings")
    val Shield by icon("Shield")
    val ShieldCheck by icon("ShieldCheck")
    val Sliders by icon("Sliders")
    val Sort by icon("Sort")
    val Trash by icon("Trash")
    val Upload by icon("Upload")
    val User by icon("User")
    val Wildcard by icon("Wildcard")
    val LayoutDashboardSelected by icon("LayoutDashboardSelected")
    val AtSignSelected by icon("AtSignSelected")
    val InboxSelected by icon("InboxSelected")
    val SlidersHorizontalSelected by icon("SlidersHorizontalSelected")
    val SettingsSelected by icon("SettingsSelected")
    val ChartCurve by icon("ChartCurve")
    val ChartBars by icon("ChartBars")
    val ShieldOff by icon("ShieldOff")

    val LayoutDashboard get() = Overview
    val SlidersHorizontal get() = Sliders
    val Passkey get() = Key
    val RefreshCw get() = Refresh
    val Plus get() = Add
    val Sparkles get() = Wildcard
    val PauseCircle get() = Pause
    val PlayCircle get() = Play
    val Trash2 get() = Trash
    val X get() = Close
    val KeyRound get() = Key
    val UserCog get() = User
    val Edit3 get() = Edit
    val MoonStar get() = Moon
    val Cpu get() = Device
    val RotateCcw get() = Refresh
    val ExternalLink get() = External
    val ClipboardPaste get() = Paste
    val MailCheck get() = CheckCircle
    val ArrowUpDown get() = Sort

    val coreFiftyOne: List<ImageVector> by lazy { uniffiCoreFiftyOneIconKeys().map(::byKey) }
}
