package dev.nythe.app.core

import dev.nythe.app.core.uniffi.NytheCore
import dev.nythe.app.core.uniffi.TrackersReportResult

/** Minimal helper bridge for stateless Rust tracker deep-link decoding. */
object NytheRustBridge {
    fun decodeTrackersDeepLink(rawUrlOrFragment: String): TrackersReportResult =
        NytheCore().use { it.decodeTrackersDeepLink(rawUrlOrFragment) }
}
