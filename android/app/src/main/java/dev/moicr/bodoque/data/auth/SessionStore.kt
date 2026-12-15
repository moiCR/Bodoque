package dev.moicr.bodoque.data.auth

import android.content.Context
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import dev.moicr.bodoque.data.api.ApiClient
import dev.moicr.bodoque.data.api.AuthUser
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.serialization.Serializable

private val Context.bodoqueDataStore by preferencesDataStore(name = "bodoque_prefs")

@Serializable
data class StoredSession(
    val token: String,
    val user: AuthUser,
)

class SessionStore(private val context: Context) {
    private val json = ApiClient.DefaultJson
    private val sessionKey = stringPreferencesKey("encrypted_session")
    private val darkModeKey = booleanPreferencesKey("is_dark_mode")

    val isDarkMode: Flow<Boolean> = context.bodoqueDataStore.data.map { prefs ->
        prefs[darkModeKey] ?: true
    }

    suspend fun setDarkMode(dark: Boolean) {
        context.bodoqueDataStore.edit { prefs ->
            prefs[darkModeKey] = dark
        }
    }

    suspend fun toggleDarkMode(): Boolean {
        var next = true
        context.bodoqueDataStore.edit { prefs ->
            val current = prefs[darkModeKey] ?: true
            next = !current
            prefs[darkModeKey] = next
        }
        return next
    }

    suspend fun loadSession(): StoredSession? {
        val prefs = context.bodoqueDataStore.data.first()
        val encrypted = prefs[sessionKey] ?: return null
        val decrypted = CryptoHelper.decrypt(encrypted) ?: return null
        return try {
            val session = json.decodeFromString<StoredSession>(decrypted)
            if (session.token.isBlank()) null else session
        } catch (_: Exception) {
            null
        }
    }

    suspend fun saveSession(token: String, user: AuthUser) {
        if (token.isBlank()) return
        val encoded = json.encodeToString(StoredSession(token = token, user = user))
        val encrypted = CryptoHelper.encrypt(encoded)
        context.bodoqueDataStore.edit { prefs ->
            prefs[sessionKey] = encrypted
        }
    }

    suspend fun updateUser(user: AuthUser) {
        val current = loadSession() ?: return
        saveSession(current.token, user)
    }

    suspend fun clearSession() {
        context.bodoqueDataStore.edit { prefs ->
            prefs.remove(sessionKey)
        }
    }
}
