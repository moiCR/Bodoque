package dev.moicr.bodoque

import dev.moicr.bodoque.data.api.HmacSigner
import org.junit.Assert.assertEquals
import org.junit.Test

class HmacSignerTest {
    @Test
    fun canonicalSignatureMatchesDesktopAndBackendVector() {
        val expected = "ffafa5de60ed134a2a04d53ae9bb9d0427b115d9bc9a4de1efd5b435cf9d11e1"
        val secret = "test-secret-key-at-least-32-bytes-long".toByteArray(Charsets.UTF_8)
        val body = """{"hello":"world"}""".toByteArray(Charsets.UTF_8)

        val upper = HmacSigner.computeSignature(
            secret = secret,
            method = "POST",
            pathAndQuery = "/contracts?status=active",
            timestamp = "1765683600",
            nonce = "550e8400-e29b-41d4-a716-446655440000",
            body = body,
        )
        val lower = HmacSigner.computeSignature(
            secret = secret,
            method = "post",
            pathAndQuery = "/contracts?status=active",
            timestamp = "1765683600",
            nonce = "550e8400-e29b-41d4-a716-446655440000",
            body = body,
        )

        assertEquals(expected, upper)
        assertEquals(expected, lower)
    }
}
