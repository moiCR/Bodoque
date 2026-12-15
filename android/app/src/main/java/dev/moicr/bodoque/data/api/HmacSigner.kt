package dev.moicr.bodoque.data.api

import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

object HmacSigner {
    const val TIMESTAMP_HEADER = "x-timestamp"
    const val NONCE_HEADER = "x-nonce"
    const val SIGNATURE_HEADER = "x-signature"

    fun sha256Hex(bytes: ByteArray): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(bytes)
        return digest.toHexString()
    }

    fun computeSignature(
        secret: ByteArray,
        method: String,
        pathAndQuery: String,
        timestamp: String,
        nonce: String,
        body: ByteArray,
    ): String {
        val bodyHash = sha256Hex(body)
        val canonical = buildString {
            append(method.uppercase())
            append('\n')
            append(pathAndQuery)
            append('\n')
            append(timestamp)
            append('\n')
            append(nonce)
            append('\n')
            append(bodyHash)
        }
        val mac = Mac.getInstance("HmacSHA256")
        mac.init(SecretKeySpec(secret, "HmacSHA256"))
        val raw = mac.doFinal(canonical.toByteArray(Charsets.UTF_8))
        return raw.toHexString()
    }

    private fun ByteArray.toHexString(): String {
        val hexChars = CharArray(size * 2)
        val alphabet = "0123456789abcdef"
        for (i in indices) {
            val v = this[i].toInt() and 0xFF
            hexChars[i * 2] = alphabet[v ushr 4]
            hexChars[i * 2 + 1] = alphabet[v and 0x0F]
        }
        return String(hexChars)
    }
}
