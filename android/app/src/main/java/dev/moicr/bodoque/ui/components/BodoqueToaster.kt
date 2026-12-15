package dev.moicr.bodoque.ui.components

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.store.NotificationType
import dev.moicr.bodoque.data.store.ToastNotification
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun BodoqueToaster(
    notifications: List<ToastNotification>,
    onDismiss: (Long) -> Unit,
    modifier: Modifier = Modifier,
) {
    AnimatedVisibility(
        visible = notifications.isNotEmpty(),
        enter = fadeIn() + slideInVertically(
            animationSpec = spring(
                stiffness = 280f,
                dampingRatio = 0.78f,
            ),
        ) { -it },
        exit = fadeOut() + slideOutVertically { -it },
        modifier = modifier
            .fillMaxWidth()
            .statusBarsPadding()
            .padding(horizontal = 16.dp, vertical = 10.dp),
    ) {
        Column(
            modifier = Modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            notifications.forEach { item ->
                key(item.id) {
                    ToastCard(item = item, onDismiss = { onDismiss(item.id) })
                }
            }
        }
    }
}

@Composable
private fun ToastCard(
    item: ToastNotification,
    onDismiss: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val (accentColor, iconRes) = when (item.kind) {
        NotificationType.Success -> colors.success to R.drawable.ic_check
        NotificationType.Error -> colors.danger to R.drawable.ic_info
        NotificationType.Warning -> colors.warning to R.drawable.ic_info
        NotificationType.Info -> colors.info to R.drawable.ic_info
    }

    val dismissState = rememberSwipeToDismissBoxState()
    LaunchedEffect(dismissState.currentValue) {
        if (dismissState.currentValue != SwipeToDismissBoxValue.Settled) {
            onDismiss()
        }
    }

    SwipeToDismissBox(
        state = dismissState,
        backgroundContent = {},
    ) {
        val shape = RoundedCornerShape(18.dp)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .shadow(elevation = 14.dp, shape = shape, clip = false)
                .clip(shape)
                .background(
                    brush = Brush.verticalGradient(
                        colors = listOf(colors.cardTop, colors.cardBottom),
                    ),
                )
                .padding(horizontal = 14.dp, vertical = 12.dp),
            verticalAlignment = Alignment.Top,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(32.dp)
                    .clip(RoundedCornerShape(10.dp))
                    .background(accentColor.copy(alpha = 0.14f)),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    painter = painterResource(iconRes),
                    contentDescription = null,
                    tint = accentColor,
                    modifier = Modifier.size(16.dp),
                )
            }

            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                AnimatedContent(
                    targetState = item.title,
                    transitionSpec = { fadeIn() togetherWith fadeOut() },
                    label = "toast_title",
                ) { title ->
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleSmall,
                        color = colors.titleForeground,
                    )
                }
                if (item.description.isNotBlank()) {
                    Text(
                        text = item.description,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                    )
                }
            }

            Box(
                modifier = Modifier
                    .size(26.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onDismiss),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    painter = painterResource(R.drawable.ic_close),
                    contentDescription = "Cerrar",
                    tint = colors.mutedForeground,
                    modifier = Modifier.size(13.dp),
                )
            }
        }
    }
}
