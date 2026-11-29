package dev.nythe.app.core

import android.content.Context
import androidx.credentials.*
import androidx.credentials.exceptions.*
import dev.nythe.app.core.uniffi.uniffiClassifyPasskeyError
import dev.nythe.app.core.uniffi.uniffiExtractWebauthnOptions
import org.json.JSONObject

object PasskeyManager {

    private fun prepareOptionsJson(optionsWrapper: JSONObject): String {
        val res = uniffiExtractWebauthnOptions(optionsWrapper.toString())
        require(res.ok) { res.error ?: "Invalid WebAuthn options" }
        return res.requestJson
    }

    suspend fun requestPasskeyAssertion(activityContext: Context, optionsWrapper: JSONObject): Result<String> =
        runCatching {
            val requestJson = prepareOptionsJson(optionsWrapper)
            val result = CredentialManager.create(activityContext).getCredential(
                activityContext,
                GetCredentialRequest(listOf(GetPublicKeyCredentialOption(requestJson)))
            )
            (result.credential as? PublicKeyCredential)?.authenticationResponseJson
                ?: error("Unexpected credential type returned by system")
        }.recoverCatching { throw IllegalStateException(classify(it)) }

    suspend fun createPasskeyCredential(activityContext: Context, optionsWrapper: JSONObject): Result<String> =
        runCatching {
            val requestJson = prepareOptionsJson(optionsWrapper)
            val result = CredentialManager.create(activityContext).createCredential(
                activityContext,
                CreatePublicKeyCredentialRequest(requestJson)
            )
            (result as? CreatePublicKeyCredentialResponse)?.registrationResponseJson
                ?: error("Unexpected registration response from Credential Manager")
        }.recoverCatching { throw IllegalStateException(classify(it)) }

    private fun classify(err: Throwable): String {
        val kind = when (err) {
            is GetCredentialCancellationException, is CreateCredentialCancellationException -> "cancelled"
            is NoCredentialException -> "no_credential"
            is GetCredentialException, is CreateCredentialException -> "credential_exception"
            else -> "other"
        }
        return uniffiClassifyPasskeyError(kind, err.message.orEmpty(), err.javaClass.simpleName)
    }
}
