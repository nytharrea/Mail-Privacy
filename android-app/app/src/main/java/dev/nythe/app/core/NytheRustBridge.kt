package dev.nythe.app.core

import dev.nythe.app.core.uniffi.TrackersReportResult
import dev.nythe.app.core.uniffi.uniffiDecodeTrackersDeepLink

/** Minimal helper bridge for stateless Rust tracker deep-link decoding. */
object NytheRustBridge {
    fun decodeTrackersDeepLink(rawUrlOrFragment: String): TrackersReportResult =
        uniffiDecodeTrackersDeepLink(rawUrlOrFragment)
}
