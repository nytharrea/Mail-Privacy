package net.mailx.android.security

import net.mailx.android.core.uniffi.BackupCodecException
import net.mailx.android.core.uniffi.uniffiDecryptBackupContainer
import net.mailx.android.core.uniffi.uniffiEncryptBackupContainer
import org.json.JSONObject
import javax.crypto.AEADBadTagException

/** Thin Android facade over Rust `mailx-security::backup_codec` (`MAILXBKP` v1). */
object EncryptedBackupCodec {
    fun encrypt(payload: JSONObject, password: CharArray): ByteArray =
        try {
            uniffiEncryptBackupContainer(payload.toString(), String(password))
        } catch (e: BackupCodecException.PasswordTooShort) {
            throw IllegalArgumentException("Backup password must contain at least 10 characters", e)
        } catch (e: BackupCodecException.InvalidFormat) {
            throw IllegalArgumentException(e.detail, e)
        } catch (e: BackupCodecException.CryptoFailure) {
            throw IllegalStateException(e.detail, e)
        }

    fun decrypt(container: ByteArray, password: CharArray): JSONObject =
        try {
            JSONObject(uniffiDecryptBackupContainer(container, String(password)))
        } catch (e: BackupCodecException.AuthenticationFailed) {
            throw AEADBadTagException("Backup authentication failed")
        } catch (e: BackupCodecException.InvalidFormat) {
            throw IllegalArgumentException(e.detail, e)
        } catch (e: BackupCodecException.PasswordTooShort) {
            throw IllegalArgumentException("Invalid backup password", e)
        } catch (e: BackupCodecException.CryptoFailure) {
            throw IllegalStateException(e.detail, e)
        }
}
