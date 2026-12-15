package dev.moicr.bodoque.ui.components

import androidx.annotation.DrawableRes
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.ui.theme.BodoqueTheme

data class ActionMenuEntry(
    val label: String,
    @param:DrawableRes val iconRes: Int,
    val isDestructive: Boolean = false,
    val onClick: () -> Unit,
)

@Composable
fun BodoqueActionMenu(
    items: List<ActionMenuEntry>,
    modifier: Modifier = Modifier,
    busy: Boolean = false,
) {
    if (items.isEmpty()) return

    val colors = BodoqueTheme.colors
    val haptic = LocalHapticFeedback.current
    var expanded by remember { mutableStateOf(false) }

    Box(modifier = modifier) {
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(CircleShape)
                .background(if (expanded) colors.surfaceHover else colors.muted.copy(alpha = 0.7f))
                .border(1.dp, colors.border.copy(alpha = 0.7f), CircleShape)
                .clickable(enabled = !busy) {
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    expanded = true
                },
            contentAlignment = Alignment.Center,
        ) {
            if (busy) {
                CircularProgressIndicator(
                    modifier = Modifier.size(15.dp),
                    strokeWidth = 2.dp,
                    color = colors.accent,
                )
            } else {
                Icon(
                    painter = painterResource(R.drawable.ic_ellipsis),
                    contentDescription = "Acciones",
                    tint = colors.foreground,
                    modifier = Modifier.size(16.dp),
                )
            }
        }

        DropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
            shape = RoundedCornerShape(16.dp),
            containerColor = colors.surface,
            tonalElevation = 0.dp,
            shadowElevation = 10.dp,
            modifier = Modifier
                .widthIn(min = 190.dp)
                .border(1.dp, colors.border, RoundedCornerShape(16.dp)),
        ) {
            items.forEach { entry ->
                val fg = if (entry.isDestructive) colors.danger else colors.titleForeground
                val iconTint = if (entry.isDestructive) colors.danger else colors.accent
                DropdownMenuItem(
                    text = {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                            modifier = Modifier.padding(vertical = 2.dp),
                        ) {
                            Icon(
                                painter = painterResource(entry.iconRes),
                                contentDescription = null,
                                tint = iconTint,
                                modifier = Modifier.size(16.dp),
                            )
                            Text(
                                text = entry.label,
                                style = MaterialTheme.typography.bodyMedium,
                                color = fg,
                            )
                        }
                    },
                    onClick = {
                        expanded = false
                        entry.onClick()
                    },
                )
            }
        }
    }
}
