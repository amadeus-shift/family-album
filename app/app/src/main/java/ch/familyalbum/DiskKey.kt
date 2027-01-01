package ch.familyalbum

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties.BLOCK_MODE_GCM
import android.security.keystore.KeyProperties.ENCRYPTION_PADDING_NONE
import android.security.keystore.KeyProperties.KEY_ALGORITHM_AES
import android.security.keystore.KeyProperties.PURPOSE_DECRYPT
import android.security.keystore.KeyProperties.PURPOSE_ENCRYPT
import java.io.File
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Encrypts everything secret on this phone. On disk it only lies wrapped by a key inside Android's keystore. */
object DiskKey {
    private const val NAME = "disk"
    private const val STORE = "AndroidKeyStore"

    fun get(context: Context): ByteArray {
        val file = File(context.noBackupFilesDir, "key")
        if (file.exists()) {
            val bytes = file.readBytes()
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, KeyStore.getInstance(STORE).apply { load(null) }.getKey(NAME, null), GCMParameterSpec(128, bytes, 0, 12))
            return cipher.doFinal(bytes, 12, bytes.size - 12)
        }
        val key = ByteArray(32).also(SecureRandom()::nextBytes)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, wrapper())
        // Complete or not at all: without this file nothing on the phone can be read again.
        val new = File(file.path + ".new")
        new.outputStream().use {
            it.write(cipher.iv + cipher.doFinal(key))
            it.fd.sync()
        }
        check(new.renameTo(file))
        return key
    }

    private fun wrapper(): SecretKey = KeyGenerator.getInstance(KEY_ALGORITHM_AES, STORE).apply {
        init(KeyGenParameterSpec.Builder(NAME, PURPOSE_ENCRYPT or PURPOSE_DECRYPT).setBlockModes(BLOCK_MODE_GCM).setEncryptionPaddings(ENCRYPTION_PADDING_NONE).setKeySize(256).build())
    }.generateKey()
}
