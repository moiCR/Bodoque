package dev.moicr.bodoque

import dev.moicr.bodoque.data.api.Product
import dev.moicr.bodoque.ui.components.filterProductsByCode
import dev.moicr.bodoque.ui.components.formatProductSelectionLabel
import org.junit.Assert.assertEquals
import org.junit.Test

class ProductSearchComboTest {
    private fun sample(id: String, code: String, name: String) = Product(
        id = id,
        code = code,
        name = name,
        defaultPrice = "5000.00",
        isActive = true,
    )

    @Test
    fun ranks_exact_code_then_prefix_then_contains_then_name() {
        val catalog = listOf(
            sample("1", "XX-999", "Bolso AB1"),
            sample("2", "ZZAB10", "Cartera"),
            sample("3", "AB123", "Zapato"),
            sample("4", "AB1", "Gorra"),
        )

        val ranked = filterProductsByCode(catalog, "ab1")
        assertEquals(listOf("4", "3", "2", "1"), ranked.map { it.id })
        assertEquals(4, filterProductsByCode(catalog, "   ").size)
    }

    @Test
    fun formats_selection_label_with_and_without_code() {
        assertEquals("B-20 · Bolso negro", formatProductSelectionLabel(sample("1", "B-20", "Bolso negro")))
        assertEquals("Camisa lisa", formatProductSelectionLabel(sample("2", "", "Camisa lisa")))
    }
}
