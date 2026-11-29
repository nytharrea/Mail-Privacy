package dev.nythe.app.core

import dev.nythe.app.core.uniffi.NytheCore
import dev.nythe.app.core.uniffi.TrackersReportResult
import dev.nythe.app.core.uniffi.uniffiGetSkeletonInfo

/** Minimal helper bridge for stateless Rust utilities (Trackers deep-link, Skeleton info). */
object NytheRustBridge {
    fun decodeTrackersDeepLink(rawUrlOrFragment: String): TrackersReportResult =
        NytheCore().use { it.decodeTrackersDeepLink(rawUrlOrFragment) }

    fun nativeGetSkeletonInfo(): String = uniffiGetSkeletonInfo()
}
