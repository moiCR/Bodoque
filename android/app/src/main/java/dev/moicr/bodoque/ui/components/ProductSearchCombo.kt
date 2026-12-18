package dev.moicr.bodoque.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.Product
import dev.moicr.bodoque.ui.theme.BodoqueTheme

private const val OPTION_ROW_HEIGHT_DP = 52
private const val EMPTY_LIST_HEIGHT_DP = 64
private const val MAX_LIST_HEIGHT_DP = 220

fun formatProductSelectionLabel(product: Product): String {
    val cleanCode = product.code.trim()
    return if (cleanCode.isNotEmpty()) "$cleanCode · ${product.name}" else product.name
}

private fun productMatchRank(product: Product, needle: String): Int? {
    val codeLower = product.code.trim().lowercase()
    if (codeLower.isNotEmpty()) {
        if (codeLower == needle) return 0
        if (codeLower.startsWith(needle)) return 1
        if (codeLower.contains(needle)) return 2
    }
    val nameLower = product.name.trim().lowercase()
    if (nameLower.startsWith(needle)) return 3
    if (nameLower.contains(needle)) return 4
    val variantHit = listOfNotNull(product.color, product.size, product.designRef)
        .any { it.lowercase().contains(needle) }
    return if (variantHit) 5 else null
}

fun filterProductsByCode(products: List<Product>, query: String): List<Product> {
    val needle = query.trim().lowercase()
    if (needle.isEmpty()) return products

    return products
        .mapNotNull { product -> productMatchRank(product, needle)?.let { rank -> rank to product } }
        .sortedWith(
            compareBy<Pair<Int, Product>> { it.first }
                .thenBy { it.second.name.lowercase() }
                .thenBy { it.second.id },
        )
        .map { it.second }
}

private fun targetComboHeight(expanded: Boolean, resultsCount: Int): Dp {
    if (!expanded) return FieldHeight
    val listHeight = if (resultsCount == 0) {
        EMPTY_LIST_HEIGHT_DP
    } else {
        (resultsCount * OPTION_ROW_HEIGHT_DP + 12).coerceAtMost(MAX_LIST_HEIGHT_DP)
    }
    return FieldHeight + 1.dp + listHeight.dp
}

@Composable
fun ProductSearchCombo(
    products: List<Product>,
    selectedProduct: Product?,
    enabled: Boolean,
    onSelectProduct: (Product) -> Unit,
    onClearSelection: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    val focusManager = LocalFocusManager.current
    val focusRequester = remember { FocusRequester() }

    val selectedLabel = selectedProduct?.let(::formatProductSelectionLabel)
    var query by remember { mutableStateOf(selectedLabel.orEmpty()) }
    var expanded by remember { mutableStateOf(false) }

    LaunchedEffect(selectedProduct?.id) {
        query = selectedProduct?.let(::formatProductSelectionLabel).orEmpty()
    }

    val effectiveQuery = if (selectedLabel != null && query.trim() == selectedLabel) "" else query
    val filtered = remember(products, effectiveQuery) {
        filterProductsByCode(products, effectiveQuery)
    }

    val targetHeight = targetComboHeight(expanded, filtered.size)
    val animatedHeight by animateDpAsState(
        targetValue = targetHeight,
        animationSpec = spring(stiffness = 340f, dampingRatio = 0.82f),
        label = "product_combo_height",
    )
    val borderColor by animateColorAsState(
        targetValue = if (expanded) colors.ring else colors.border.copy(alpha = 0.85f),
        animationSpec = tween(180),
        label = "product_combo_border",
    )
    val labelColor by animateColorAsState(
        targetValue = if (expanded) colors.accent else colors.mutedForeground,
        animationSpec = tween(180),
        label = "product_combo_label",
    )
    val chevronRotation by animateFloatAsState(
        targetValue = if (expanded) 180f else 0f,
        animationSpec = spring(stiffness = 380f, dampingRatio = 0.80f),
        label = "product_combo_chevron",
    )
    val listAlpha by animateFloatAsState(
        targetValue = if (expanded) 1f else 0f,
        animationSpec = tween(if (expanded) 200 else 110),
        label = "product_combo_alpha",
    )

    val shape = RoundedCornerShape(FieldRadius)
    val showClear = query.isNotBlank() || selectedProduct != null

    Column(
        modifier = modifier
            .fillMaxWidth()
            .height(animatedHeight)
            .shadow(
                elevation = if (expanded || animatedHeight > FieldHeight + 2.dp) 16.dp else 0.dp,
                shape = shape,
                clip = false,
            )
            .clip(shape)
            .background(colors.surface)
            .border(1.dp, borderColor, shape),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(FieldHeight)
                .clickable(enabled = enabled) { focusRequester.requestFocus() }
                .padding(horizontal = 14.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Icon(
                painter = painterResource(R.drawable.ic_search),
                contentDescription = null,
                tint = labelColor,
                modifier = Modifier.size(16.dp),
            )

            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = "Producto (código o nombre)",
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = FontWeight.Medium,
                        color = labelColor,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    if (selectedProduct != null) {
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(999.dp))
                                .background(colors.accent.copy(alpha = 0.14f))
                                .padding(horizontal = 7.dp, vertical = 1.dp),
                        ) {
                            Text(
                                text = formatColones(selectedProduct.defaultPrice),
                                style = MaterialTheme.typography.labelSmall,
                                fontWeight = FontWeight.SemiBold,
                                color = colors.accent,
                            )
                        }
                    }
                }

                Box(contentAlignment = Alignment.CenterStart) {
                    if (query.isEmpty()) {
                        Text(
                            text = "Buscar por código o nombre...",
                            style = MaterialTheme.typography.bodyMedium,
                            color = colors.mutedForeground,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    BasicTextField(
                        value = query,
                        onValueChange = { next ->
                            query = next
                            expanded = true
                            if (selectedProduct != null && next.trim() != selectedLabel) {
                                onClearSelection()
                            }
                        },
                        enabled = enabled,
                        singleLine = true,
                        textStyle = MaterialTheme.typography.bodyMedium.copy(color = colors.titleForeground),
                        cursorBrush = SolidColor(colors.accent),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                        keyboardActions = KeyboardActions(
                            onDone = {
                                val first = filtered.firstOrNull()
                                if (first != null) {
                                    query = formatProductSelectionLabel(first)
                                    expanded = false
                                    onSelectProduct(first)
                                    focusManager.clearFocus()
                                }
                            },
                        ),
                        modifier = Modifier
                            .fillMaxWidth()
                            .focusRequester(focusRequester)
                            .onFocusChanged { focus ->
                                if (focus.isFocused && enabled) {
                                    expanded = true
                                }
                            },
                    )
                }
            }

            if (showClear && enabled) {
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .clickable {
                            query = ""
                            onClearSelection()
                            expanded = true
                            focusRequester.requestFocus()
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        painter = painterResource(R.drawable.ic_close),
                        contentDescription = "Limpiar producto",
                        tint = colors.mutedForeground,
                        modifier = Modifier.size(14.dp),
                    )
                }
            }

            Box(
                modifier = Modifier
                    .size(28.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(enabled = enabled) {
                        val next = !expanded
                        expanded = next
                        if (next) {
                            focusRequester.requestFocus()
                        } else {
                            focusManager.clearFocus()
                        }
                    },
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    painter = painterResource(R.drawable.ic_chevron_down),
                    contentDescription = "Mostrar productos",
                    tint = if (expanded) colors.accent else colors.mutedForeground,
                    modifier = Modifier
                        .size(16.dp)
                        .graphicsLayer { rotationZ = chevronRotation },
                )
            }
        }

        if (expanded || listAlpha > 0.01f) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .alpha(listAlpha),
            ) {
                HorizontalDivider(color = colors.border.copy(alpha = 0.55f))
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(max = MAX_LIST_HEIGHT_DP.dp)
                        .verticalScroll(rememberScrollState())
                        .padding(6.dp),
                    verticalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    if (filtered.isEmpty()) {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(vertical = 18.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = "Sin productos para esa búsqueda",
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.mutedForeground,
                            )
                        }
                    } else {
                        filtered.forEach { product ->
                            val isSelected = selectedProduct?.id == product.id
                            val variant = product.variantSummary()

                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(10.dp))
                                    .background(
                                        if (isSelected) {
                                            colors.primary.copy(alpha = if (colors.isDark) 0.24f else 0.12f)
                                        } else {
                                            colors.surface
                                        },
                                    )
                                    .clickable {
                                        query = formatProductSelectionLabel(product)
                                        expanded = false
                                        onSelectProduct(product)
                                        focusManager.clearFocus()
                                    }
                                    .padding(horizontal = 10.dp, vertical = 8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Column(
                                    modifier = Modifier
                                        .weight(1f)
                                        .padding(end = 8.dp),
                                    verticalArrangement = Arrangement.spacedBy(2.dp),
                                ) {
                                    Row(
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                                    ) {
                                        if (product.code.isNotBlank()) {
                                            Box(
                                                modifier = Modifier
                                                    .clip(RoundedCornerShape(6.dp))
                                                    .background(colors.accent.copy(alpha = 0.14f))
                                                    .padding(horizontal = 6.dp, vertical = 1.dp),
                                            ) {
                                                Text(
                                                    text = product.code,
                                                    style = MaterialTheme.typography.labelSmall,
                                                    fontWeight = FontWeight.SemiBold,
                                                    color = colors.accent,
                                                )
                                            }
                                        }
                                        Text(
                                            text = product.name,
                                            style = MaterialTheme.typography.bodyMedium,
                                            fontWeight = FontWeight.Medium,
                                            color = colors.titleForeground,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                    if (variant.isNotEmpty()) {
                                        Text(
                                            text = variant,
                                            style = MaterialTheme.typography.bodySmall,
                                            color = colors.mutedForeground,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                }

                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    Text(
                                        text = formatColones(product.defaultPrice),
                                        style = MaterialTheme.typography.labelMedium,
                                        fontWeight = FontWeight.SemiBold,
                                        color = colors.titleForeground,
                                    )
                                    if (isSelected) {
                                        Icon(
                                            painter = painterResource(R.drawable.ic_check),
                                            contentDescription = null,
                                            tint = colors.accent,
                                            modifier = Modifier.size(14.dp),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
