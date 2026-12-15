package dev.moicr.bodoque

import dev.moicr.bodoque.data.api.CustomersApi
import dev.moicr.bodoque.data.api.UpdateCustomerLocationPayload
import dev.moicr.bodoque.data.location.NavigationHelper
import org.junit.Assert.assertEquals
import org.junit.Test

class NavigationHelperTest {
    @Test
    fun buildsExactWazeAndGoogleMapsUrisWithDecimalDots() {
        val lat = 9.86442
        val lng = -83.91944
        assertEquals("9.86442, -83.91944", NavigationHelper.formatCoordinates(lat, lng))
        assertEquals(
            "https://waze.com/ul?ll=9.864420,-83.919440&navigate=yes",
            NavigationHelper.wazeUri(lat, lng),
        )
        assertEquals(
            "google.navigation:q=9.864420,-83.919440",
            NavigationHelper.googleMapsNavUri(lat, lng),
        )
        assertEquals(
            "https://www.google.com/maps/dir/?api=1&destination=9.864420,-83.919440",
            NavigationHelper.googleMapsWebUri(lat, lng),
        )
    }

    @Test
    fun sanitizesPhoneNumbersAndSerializesExplicitNullLocationPayload() {
        assertEquals("+50688889999", NavigationHelper.sanitizePhoneForTel(" +506 8888-9999 "))
        assertEquals("72799671", NavigationHelper.sanitizePhoneForTel("7279-9671"))
        assertEquals("", NavigationHelper.sanitizePhoneForTel("abc"))

        val clearJson = CustomersApi.ExplicitNullsJson.encodeToString(
            UpdateCustomerLocationPayload(latitude = null, longitude = null),
        )
        assertEquals("""{"latitude":null,"longitude":null}""", clearJson)

        val setJson = CustomersApi.ExplicitNullsJson.encodeToString(
            UpdateCustomerLocationPayload(latitude = 9.86442, longitude = -83.91944),
        )
        assertEquals("""{"latitude":9.86442,"longitude":-83.91944}""", setJson)
    }
}
