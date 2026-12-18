package dev.moicr.bodoque

import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.ManagedUser
import dev.moicr.bodoque.data.store.UserStore
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class UserStoreTest {
    @Test
    fun caches_lazy_list_upserts_and_clears() = runTest {
        var calls = 0
        val store = UserStore {
            calls += 1
            ApiResult.Success(
                listOf(
                    ManagedUser(
                        id = "u-1",
                        email = "admin@bodoque.com",
                        username = "admin",
                        name = "Admin",
                        role = "admin",
                        isActive = true,
                    ),
                ),
            )
        }

        assertFalse(store.state.value.loaded)
        assertTrue(store.load() is ApiResult.Success)
        assertEquals(1, calls)
        assertTrue(store.state.value.loaded)

        assertTrue(store.load() is ApiResult.Success)
        assertEquals(1, calls)

        val created = ManagedUser(
            id = "u-2",
            email = "luis@bodoque.com",
            username = "luis",
            name = "Luis",
            role = "staff",
            isActive = true,
        )
        store.upsert(created)
        assertEquals(2, store.state.value.users.size)
        assertEquals("luis", store.state.value.users.first().username)

        store.upsert(created.copy(role = "admin", isActive = false))
        assertEquals(2, store.state.value.users.size)
        assertEquals("admin", store.state.value.users.first().role)
        assertFalse(store.state.value.users.first().isActive)

        assertTrue(store.load(forceRefresh = true) is ApiResult.Success)
        assertEquals(2, calls)

        store.clear()
        assertFalse(store.state.value.loaded)
        assertTrue(store.state.value.users.isEmpty())
    }
}
