package dev.nythe.app.security

import dev.nythe.app.core.uniffi.BackupCodecException
import dev.nythe.app.core.uniffi.uniffiBackupPolicy
import dev.nythe.app.core.uniffi.uniffiDecryptBackupContainer
import dev.nythe.app.core.uniffi.uniffiEncryptBackupContainer
import org.json.JSONObject
import javax.crypto.AEADBadTagException

/** Thin Android facade over Rust `nythe-security::backup_codec` (`NYTHEBKP` v1). */
object EncryptedBackupCodec {
    fun encrypt(payload: JSONObject, password: CharArray): ByteArray =
        try {
            uniffiEncryptBackupContainer(payload.toString(), String(password))
        } catch (e: BackupCodecException.PasswordTooShort) {
            throw IllegalArgumentException(uniffiBackupPolicy().passwordTooShortError, e)
        } catch (e: BackupCodecException.InvalidFormat) {
            throw IllegalArgumentException(e.detail, e)
        } catch (e: BackupCodecException.CryptoFailure) {
            throw IllegalStateException(e.detail, e)
        }

    fun decrypt(container: ByteArray, password: CharArray): JSONObject =
        try {
            JSONObject(uniffiDecryptBackupContainer(container, String(password)))
        } catch (e: BackupCodecException.AuthenticationFailed) {
            throw AEADBadTagException(uniffiBackupPolicy().authFailedError)
        } catch (e: BackupCodecException.InvalidFormat) {
            throw IllegalArgumentException(e.detail, e)
        } catch (e: BackupCodecException.PasswordTooShort) {
            throw IllegalArgumentException(uniffiBackupPolicy().invalidPasswordError, e)
        } catch (e: BackupCodecException.CryptoFailure) {
            throw IllegalStateException(e.detail, e)
        }
}
