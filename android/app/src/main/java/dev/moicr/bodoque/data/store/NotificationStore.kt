package dev.moicr.bodoque.data.store

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.concurrent.atomic.AtomicLong

enum class NotificationType(val autoDismissMs: Long) {
    Success(3500L),
    Info(3500L),
    Warning(5000L),
    Error(5000L),
}

data class ToastNotification(
    val id: Long,
    val kind: NotificationType,
    val title: String,
    val description: String = "",
)

class NotificationStore {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val nextId = AtomicLong(1L)
    private val timers = mutableMapOf<Long, Job>()

    private val _notifications = MutableStateFlow<List<ToastNotification>>(emptyList())
    val notifications: StateFlow<List<ToastNotification>> = _notifications.asStateFlow()

    fun send(kind: NotificationType, title: String, description: String = "") {
        val id = nextId.getAndIncrement()
        val item = ToastNotification(
            id = id,
            kind = kind,
            title = title,
            description = description,
        )

        var droppedId: Long? = null
        _notifications.update { current ->
            val updated = (current + item)
            if (updated.size > MAX_TOASTS) {
                droppedId = updated.first().id
                updated.drop(1)
            } else {
                updated
            }
        }
        droppedId?.let { timers.remove(it)?.cancel() }

        timers[id] = scope.launch {
            delay(kind.autoDismissMs)
            dismiss(id)
        }
    }

    fun dismiss(id: Long) {
        timers.remove(id)?.cancel()
        _notifications.update { current -> current.filterNot { it.id == id } }
    }

    fun clear() {
        timers.values.forEach { it.cancel() }
        timers.clear()
        _notifications.value = emptyList()
    }

    companion object {
        const val MAX_TOASTS = 3
    }
}
