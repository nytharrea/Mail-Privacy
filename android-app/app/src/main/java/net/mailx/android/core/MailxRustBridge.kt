package net.mailx.android.core

import net.mailx.android.core.uniffi.AliasRow
import net.mailx.android.core.uniffi.MailxCore
import net.mailx.android.core.uniffi.TrackersReportResult
import net.mailx.android.core.uniffi.uniffiGetSkeletonInfo

/** Minimal helper bridge for stateless Rust utilities (Autofill suggestions, Trackers deep-link, Skeleton info). */
object MailxRustBridge {
    fun decodeTrackersDeepLink(rawUrlOrFragment: String): TrackersReportResult =
        MailxCore().use { it.decodeTrackersDeepLink(rawUrlOrFragment) }

    fun resolveAutofillSuggestions(
        cachedAliasesJson: String,
        hostOrPackage: String,
        nowUnix: Long = System.currentTimeMillis() / 1000L
    ): List<AliasRow> = MailxCore().use { core ->
        core.setCachedAliasesJson(cachedAliasesJson)
        core.autofillSuggestions(hostOrPackage, nowUnix)
    }

    fun extractServiceLabel(rawHostOrPackage: String): String =
        MailxCore().use { it.extractServiceLabel(rawHostOrPackage) }

    fun nativeGetSkeletonInfo(): String = uniffiGetSkeletonInfo()
}
