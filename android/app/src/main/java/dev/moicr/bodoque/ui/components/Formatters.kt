package dev.moicr.bodoque.ui.components

import java.math.BigDecimal
import java.math.RoundingMode
import java.text.DecimalFormat
import java.text.DecimalFormatSymbols
import java.time.LocalDate
import java.util.Locale

private val usSymbols = DecimalFormatSymbols(Locale.US)
private val intColonesFormat = DecimalFormat("#,##0", usSymbols)
private val decColonesFormat = DecimalFormat("#,##0.00", usSymbols)

fun formatColones(raw: String): String {
    val value = raw.trim().replace(",", "").toBigDecimalOrNull() ?: return "₡0"
    val scaled = value.setScale(2, RoundingMode.HALF_UP)
    val absVal = scaled.abs()
    val sign = if (scaled < BigDecimal.ZERO) "-" else ""
    val cents = absVal.remainder(BigDecimal.ONE)
    val formatted = if (cents.compareTo(BigDecimal.ZERO) == 0) {
        intColonesFormat.format(absVal.toBigInteger())
    } else {
        decColonesFormat.format(absVal)
    }
    return "${sign}₡$formatted"
}

fun isPositiveAmount(raw: String): Boolean {
    val value = raw.trim().replace(",", "").toDoubleOrNull() ?: return false
    return value.isFinite() && value > 0.004
}

fun parsePositiveMoney(raw: String, fieldName: String, allowZero: Boolean = true): Result<String> {
    val cleaned = raw.trim()
        .removePrefix("₡")
        .replace(",", "")
        .trim()
    val value = cleaned.toDoubleOrNull()
        ?: return Result.failure(IllegalArgumentException("$fieldName debe ser un monto válido"))
    if (!value.isFinite() || (if (allowZero) value < 0.0 else value <= 0.0)) {
        val msg = if (allowZero) {
            "$fieldName debe ser mayor o igual a 0"
        } else {
            "$fieldName debe ser mayor a 0"
        }
        return Result.failure(IllegalArgumentException(msg))
    }
    val formatted = String.format(Locale.US, "%.2f", value)
    return Result.success(formatted)
}

fun customerInitials(name: String): String {
    val parts = name.trim().split(Regex("\\s+")).filter { it.isNotEmpty() }
    return when {
        parts.isEmpty() -> "CL"
        parts.size == 1 -> parts[0].take(2).uppercase()
        else -> "${parts.first().first().uppercaseChar()}${parts.last().first().uppercaseChar()}"
    }
}

fun todayIsoDate(): String = LocalDate.now().toString()

fun addDaysIso(isoDate: String, days: Long): String {
    return try {
        LocalDate.parse(isoDate.trim()).plusDays(days).toString()
    } catch (_: Exception) {
        isoDate
    }
}

fun formatMoneyInputInitial(raw: String): String {
    val bd = raw.trim().replace(",", "").toBigDecimalOrNull() ?: return ""
    val normalized = bd.stripTrailingZeros()
    return if (normalized.scale() <= 0) normalized.toPlainString() else bd.setScale(2, RoundingMode.HALF_UP).toPlainString()
}
