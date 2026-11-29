package net.mailx.android.service

import android.app.PendingIntent
import android.app.assist.AssistStructure
import android.content.Intent
import android.os.CancellationSignal
import android.service.autofill.AutofillService
import android.service.autofill.Dataset
import android.service.autofill.FillCallback
import android.service.autofill.FillRequest
import android.service.autofill.FillResponse
import android.service.autofill.SaveCallback
import android.service.autofill.SaveRequest
import android.text.InputType
import android.view.View
import android.view.autofill.AutofillId
import android.view.autofill.AutofillValue
import android.widget.RemoteViews
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import net.mailx.android.R
import net.mailx.android.core.MailxRustBridge
import net.mailx.android.core.SecurePrefsManager
import net.mailx.android.ui.intent.AutofillCreateAliasActivity

/**
 * Native Android AutofillService backed by Rust core (`MailxRustBridge.resolveAutofillSuggestions`
 * and `extractServiceLabel`). Suggests up to 3 matching active aliases for the current web domain
 * or app package, plus a 1-tap "Create new Mailx alias" dataset that creates a real server-backed
 * alias via `AutofillCreateAliasActivity`.
 */
class MailxAutofillService : AutofillService() {

    private val serviceScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    override fun onFillRequest(
        request: FillRequest,
        cancellationSignal: CancellationSignal,
        callback: FillCallback
    ) {
        val structure = request.fillContexts.lastOrNull()?.structure
        if (structure == null) {
            callback.onSuccess(null)
            return
        }

        val scan = scanAssistStructure(structure)
        if (scan.emailIds.isEmpty()) {
            callback.onSuccess(null)
            return
        }

        val job = serviceScope.launch {
            try {
                val stored = SecurePrefsManager(applicationContext).readDurableSnapshot()
                val bearerToken = stored.optString("bearer_token", "").trim()
                if (bearerToken.isEmpty()) {
                    callback.onSuccess(null)
                    return@launch
                }

                val cachedAliasesJson = stored.optString("cached_aliases", "")
                val defaultDomain = stored.optString("default_domain", "").trim().ifEmpty { "mailx.net" }
                val hostOrPackage = scan.webDomain.ifBlank { scan.packageName }

                val serviceLabel = runCatching {
                    MailxRustBridge.extractServiceLabel(hostOrPackage)
                }.getOrDefault("")

                val suggestions = runCatching {
                    MailxRustBridge.resolveAutofillSuggestions(
                        cachedAliasesJson = cachedAliasesJson,
                        hostOrPackage = hostOrPackage
                    )
                }.getOrDefault(emptyList())

                val responseBuilder = FillResponse.Builder()
                var datasetCount = 0

                suggestions.take(MAX_EXISTING_SUGGESTIONS).forEach { row ->
                    val aliasAddress = if (row.domain.isNotBlank()) {
                        "${row.local}@${row.domain}"
                    } else {
                        row.local
                    }
                    if (aliasAddress.isBlank()) return@forEach
                    val presentation = RemoteViews(packageName, R.layout.autofill_suggestion_item).apply {
                        setTextViewText(R.id.autofill_title, aliasAddress)
                        val subtitle = row.description.ifBlank {
                            if (row.pinned) "Pinned Mailx alias" else "Mailx alias"
                        }
                        setTextViewText(R.id.autofill_subtitle, subtitle)
                    }
                    val dsBuilder = Dataset.Builder(presentation)
                    val value = AutofillValue.forText(aliasAddress)
                    scan.emailIds.forEach { autofillId ->
                        dsBuilder.setValue(autofillId, value, presentation)
                    }
                    responseBuilder.addDataset(dsBuilder.build())
                    datasetCount++
                }

                val createTitle = if (serviceLabel.isNotBlank()) {
                    "New Mailx alias for $serviceLabel"
                } else {
                    "Create new Mailx alias"
                }
                val createSubtitle = "Generate on @$defaultDomain & fill"
                val createPresentation = RemoteViews(packageName, R.layout.autofill_suggestion_item).apply {
                    setTextViewText(R.id.autofill_title, createTitle)
                    setTextViewText(R.id.autofill_subtitle, createSubtitle)
                }

                val authIntent = Intent(applicationContext, AutofillCreateAliasActivity::class.java).apply {
                    putParcelableArrayListExtra(
                        AutofillCreateAliasActivity.EXTRA_AUTOFILL_IDS,
                        ArrayList(scan.emailIds)
                    )
                    putExtra(AutofillCreateAliasActivity.EXTRA_SERVICE_LABEL, serviceLabel)
                    putExtra(AutofillCreateAliasActivity.EXTRA_HOST_OR_PACKAGE, hostOrPackage)
                }
                val pendingIntent = PendingIntent.getActivity(
                    applicationContext,
                    (hostOrPackage.hashCode() and 0x7FFF) + 4100,
                    authIntent,
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
                )

                val createDatasetBuilder = Dataset.Builder(createPresentation)
                    .setAuthentication(pendingIntent.intentSender)
                scan.emailIds.forEach { autofillId ->
                    createDatasetBuilder.setValue(autofillId, AutofillValue.forText(""))
                }
                responseBuilder.addDataset(createDatasetBuilder.build())
                datasetCount++

                if (datasetCount > 0) {
                    callback.onSuccess(responseBuilder.build())
                } else {
                    callback.onSuccess(null)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Throwable) {
                callback.onSuccess(null)
            }
        }

        cancellationSignal.setOnCancelListener { job.cancel() }
    }

    override fun onSaveRequest(request: SaveRequest, callback: SaveCallback) {
        callback.onSuccess()
    }

    override fun onDestroy() {
        serviceScope.cancel()
        super.onDestroy()
    }

    private data class StructureScanResult(
        val emailIds: List<AutofillId>,
        val webDomain: String,
        val packageName: String
    )

    private fun scanAssistStructure(structure: AssistStructure): StructureScanResult {
        val ids = LinkedHashSet<AutofillId>()
        var foundWebDomain = ""
        val pkgName = structure.activityComponent?.packageName.orEmpty()

        // Never suggest autofill inside Mailx itself.
        if (pkgName == packageName) {
            return StructureScanResult(emptyList(), "", pkgName)
        }

        fun visit(node: AssistStructure.ViewNode) {
            if (foundWebDomain.isBlank()) {
                node.webDomain?.trim()?.takeIf { it.isNotBlank() }?.let { foundWebDomain = it }
            }
            val autofillId = node.autofillId
            if (autofillId != null && isEmailField(node)) {
                ids.add(autofillId)
            }
            for (i in 0 until node.childCount) {
                visit(node.getChildAt(i))
            }
        }

        for (i in 0 until structure.windowNodeCount) {
            structure.getWindowNodeAt(i).rootViewNode?.let { visit(it) }
        }

        return StructureScanResult(
            emailIds = ids.toList(),
            webDomain = foundWebDomain,
            packageName = pkgName
        )
    }

    private fun isEmailField(node: AssistStructure.ViewNode): Boolean {
        if (node.autofillType != View.AUTOFILL_TYPE_TEXT) return false
        val inputType = node.inputType
        val variation = inputType and InputType.TYPE_MASK_VARIATION
        val isPassword = variation == InputType.TYPE_TEXT_VARIATION_PASSWORD ||
            variation == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD ||
            variation == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
        if (isPassword) return false

        val hints = node.autofillHints.orEmpty()
        if (hints.any { h ->
                h.equals(View.AUTOFILL_HINT_EMAIL_ADDRESS, ignoreCase = true) ||
                    h.contains("email", ignoreCase = true)
            }
        ) {
            return true
        }

        if (variation == InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS ||
            variation == InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS
        ) {
            return true
        }

        val htmlInfo = node.htmlInfo
        if (htmlInfo != null && htmlInfo.tag.equals("input", ignoreCase = true)) {
            val attrs = htmlInfo.attributes.orEmpty()
            val htmlType = attrs.firstOrNull { it.first.equals("type", ignoreCase = true) }?.second.orEmpty()
            if (htmlType.equals("password", ignoreCase = true) || htmlType.equals("hidden", ignoreCase = true)) {
                return false
            }
            if (htmlType.equals("email", ignoreCase = true)) return true
            val htmlMeta = attrs.filter {
                it.first.equals("name", ignoreCase = true) ||
                    it.first.equals("id", ignoreCase = true) ||
                    it.first.equals("autocomplete", ignoreCase = true) ||
                    it.first.equals("placeholder", ignoreCase = true)
            }.joinToString(" ") { it.second.orEmpty() }
            if (looksLikeEmailMetadata(htmlMeta)) return true
        }

        val viewMeta = listOfNotNull(node.idEntry, node.hint, node.contentDescription?.toString())
            .joinToString(" ")
        return looksLikeEmailMetadata(viewMeta)
    }

    private fun looksLikeEmailMetadata(raw: String): Boolean {
        if (raw.isBlank()) return false
        val lower = raw.lowercase()
        if (lower.contains("password") || lower.contains("passcode") || lower.contains("otp") || lower.contains("search")) {
            return false
        }
        return lower.contains("email") || lower.contains("e-mail") || lower.contains("eposta") || lower.contains("e-posta")
    }

    companion object {
        private const val MAX_EXISTING_SUGGESTIONS = 3
    }
}
