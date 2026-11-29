package net.mailx.android.core

import net.mailx.android.core.uniffi.MailxCore
import net.mailx.android.core.uniffi.TrackersReportResult
import net.mailx.android.core.uniffi.uniffiGetSkeletonInfo

/** Minimal helper bridge for stateless Rust utilities (Trackers deep-link, Skeleton info). */
object MailxRustBridge {
    fun decodeTrackersDeepLink(rawUrlOrFragment: String): TrackersReportResult =
        MailxCore().use { it.decodeTrackersDeepLink(rawUrlOrFragment) }

    fun nativeGetSkeletonInfo(): String = uniffiGetSkeletonInfo()
}
