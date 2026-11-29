package net.mailx.android.service

import android.app.PendingIntent
import android.app.assist.AssistStructure
import android.content.Intent
import android.os.CancellationSignal
import android.service.autofill.*
import android.text.InputType
import android.view.View
import android.view.autofill.AutofillId
import android.view.autofill.AutofillValue
import android.widget.RemoteViews
import kotlinx.coroutines.*
import net.mailx.android.R
import net.mailx.android.core.AndroidSecureStoreAdapter
import net.mailx.android.core.SecurePrefsManager
import net.mailx.android.core.uniffi.AutofillFieldSignalsRecord
import net.mailx.android.core.uniffi.uniffiClassifyAutofillField
import net.mailx.android.core.uniffi.uniffiReadAutofillFillPlan
import net.mailx.android.ui.intent.AutofillCreateAliasActivity

/**
 * Native Android AutofillService powered by Rust (`uniffiClassifyAutofillField` & `uniffiReadAutofillFillPlan`).
 * Android only walks the AssistStructure tree and constructs OS Datasets; all ranking, heuristics, and copy live in Rust.
 */
class MailxAutofillService : AutofillService() {

    private val serviceScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    override fun onFillRequest(request: FillRequest, cancellationSignal: CancellationSignal, callback: FillCallback) {
        val structure = request.fillContexts.lastOrNull()?.structure ?: return callback.onSuccess(null)
        val scan = scanAssistStructure(structure)
        if (scan.emailIds.isEmpty()) return callback.onSuccess(null)

        val job = serviceScope.launch {
            try {
                val hostOrPackage = scan.webDomain.ifBlank { scan.packageName }
                val port = AndroidSecureStoreAdapter(SecurePrefsManager(applicationContext))
                val plan = uniffiReadAutofillFillPlan(port, hostOrPackage, MAX_EXISTING_SUGGESTIONS)
                if (!plan.configured) return@launch callback.onSuccess(null)

                val responseBuilder = FillResponse.Builder()
                plan.suggestions.forEach { entry ->
                    val presentation = buildPresentation(entry.address, entry.subtitle)
                    val ds = Dataset.Builder(presentation)
                    val value = AutofillValue.forText(entry.address)
                    scan.emailIds.forEach { ds.setValue(it, value, presentation) }
                    responseBuilder.addDataset(ds.build())
                }

                val authIntent = Intent(applicationContext, AutofillCreateAliasActivity::class.java).apply {
                    putParcelableArrayListExtra(AutofillCreateAliasActivity.EXTRA_AUTOFILL_IDS, ArrayList(scan.emailIds))
                    putExtra(AutofillCreateAliasActivity.EXTRA_SERVICE_LABEL, plan.serviceLabel)
                    putExtra(AutofillCreateAliasActivity.EXTRA_HOST_OR_PACKAGE, hostOrPackage)
                }
                val pendingIntent = PendingIntent.getActivity(
                    applicationContext,
                    (hostOrPackage.hashCode() and 0x7FFF) + 4100,
                    authIntent,
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
                )
                val createDs = Dataset.Builder(buildPresentation(plan.createTitle, plan.createSubtitle))
                    .setAuthentication(pendingIntent.intentSender)
                scan.emailIds.forEach { createDs.setValue(it, AutofillValue.forText("")) }
                responseBuilder.addDataset(createDs.build())
                callback.onSuccess(responseBuilder.build())
            } catch (e: CancellationException) {
                throw e
            } catch (_: Throwable) {
                callback.onSuccess(null)
            }
        }
        cancellationSignal.setOnCancelListener { job.cancel() }
    }

    override fun onSaveRequest(request: SaveRequest, callback: SaveCallback) = callback.onSuccess()

    override fun onDestroy() {
        serviceScope.cancel()
        super.onDestroy()
    }

    private fun buildPresentation(title: String, subtitle: String) =
        RemoteViews(packageName, R.layout.autofill_suggestion_item).apply {
            setTextViewText(R.id.autofill_title, title)
            setTextViewText(R.id.autofill_subtitle, subtitle)
        }

    private data class StructureScanResult(val emailIds: List<AutofillId>, val webDomain: String, val packageName: String)

    private fun scanAssistStructure(structure: AssistStructure): StructureScanResult {
        val pkgName = structure.activityComponent?.packageName.orEmpty()
        if (pkgName == packageName) return StructureScanResult(emptyList(), "", pkgName)

        val ids = LinkedHashSet<AutofillId>()
        var foundWebDomain = ""
        fun visit(node: AssistStructure.ViewNode) {
            if (foundWebDomain.isBlank()) node.webDomain?.trim()?.takeIf { it.isNotBlank() }?.let { foundWebDomain = it }
            node.autofillId?.let { if (isEmailField(node)) ids.add(it) }
            for (i in 0 until node.childCount) visit(node.getChildAt(i))
        }
        for (i in 0 until structure.windowNodeCount) structure.getWindowNodeAt(i).rootViewNode?.let(::visit)
        return StructureScanResult(ids.toList(), foundWebDomain, pkgName)
    }

    private fun isEmailField(node: AssistStructure.ViewNode): Boolean {
        val variation = node.inputType and InputType.TYPE_MASK_VARIATION
        val isPassword = variation == InputType.TYPE_TEXT_VARIATION_PASSWORD ||
            variation == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD ||
            variation == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
        val isEmailVar = variation == InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS ||
            variation == InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS
        val htmlInfo = node.htmlInfo
        val attrs = htmlInfo?.attributes.orEmpty()
        val htmlType = attrs.firstOrNull { it.first.equals("type", true) }?.second.orEmpty()
        val htmlMeta = attrs.filter { it.first.lowercase() in setOf("name", "id", "autocomplete", "placeholder") }
            .joinToString(" ") { it.second.orEmpty() }
        val viewMeta = listOfNotNull(node.idEntry, node.hint, node.contentDescription?.toString()).joinToString(" ")
        return uniffiClassifyAutofillField(
            AutofillFieldSignalsRecord(
                isTextAutofill = node.autofillType == View.AUTOFILL_TYPE_TEXT,
                isPasswordInput = isPassword,
                isEmailInputVariation = isEmailVar,
                autofillHints = node.autofillHints?.toList().orEmpty(),
                htmlTag = htmlInfo?.tag.orEmpty(),
                htmlType = htmlType,
                htmlMeta = htmlMeta,
                viewMeta = viewMeta
            )
        )
    }

    companion object {
        private const val MAX_EXISTING_SUGGESTIONS = 3u
    }
}
