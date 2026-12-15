use std::time::Duration;

use gpui::{App, Context, Entity, Global, SharedString};

pub const MAX_TOASTS: usize = 4;
const SUCCESS_INFO_DURATION: Duration = Duration::from_millis(4000);
const WARN_ERROR_DURATION: Duration = Duration::from_millis(5500);
const EXIT_DURATION: Duration = Duration::from_millis(260);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationType {
    Success,
    Error,
    Warning,
    Info,
}

impl NotificationType {
    pub fn auto_dismiss_duration(self) -> Duration {
        match self {
            Self::Success | Self::Info => SUCCESS_INFO_DURATION,
            Self::Warning | Self::Error => WARN_ERROR_DURATION,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastNotification {
    pub id: u64,
    pub kind: NotificationType,
    pub title: SharedString,
    pub description: SharedString,
    pub closing: bool,
}

#[derive(Default)]
struct NotificationQueue {
    next_id: u64,
    items: Vec<ToastNotification>,
}

impl NotificationQueue {
    fn push(
        &mut self,
        kind: NotificationType,
        title: SharedString,
        description: SharedString,
    ) -> (u64, Vec<u64>) {
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let id = self.next_id;
        self.items.push(ToastNotification {
            id,
            kind,
            title,
            description,
            closing: false,
        });

        let mut overflow_ids = Vec::new();
        let mut active_count = self.items.iter().filter(|t| !t.closing).count();
        if active_count > MAX_TOASTS {
            for item in &mut self.items {
                if active_count <= MAX_TOASTS {
                    break;
                }
                if !item.closing {
                    item.closing = true;
                    overflow_ids.push(item.id);
                    active_count = active_count.saturating_sub(1);
                }
            }
        }

        if self.items.len() > MAX_TOASTS * 2 {
            let drain_count = self.items.len() - MAX_TOASTS * 2;
            self.items.drain(0..drain_count);
        }

        (id, overflow_ids)
    }

    fn mark_closing(&mut self, id: u64) -> bool {
        if let Some(item) = self.items.iter_mut().find(|t| t.id == id && !t.closing) {
            item.closing = true;
            return true;
        }
        false
    }

    fn remove(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|t| t.id != id);
        self.items.len() != before
    }

    fn clear(&mut self) {
        self.items.clear();
    }
}

pub struct NotificationCenter {
    queue: NotificationQueue,
}

impl NotificationCenter {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            queue: NotificationQueue::default(),
        }
    }

    pub fn items(&self) -> &[ToastNotification] {
        &self.queue.items
    }

    pub fn push(
        &mut self,
        kind: NotificationType,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> u64 {
        let (id, overflow_ids) = self.queue.push(kind, title.into(), description.into());
        cx.notify();

        let duration = kind.auto_dismiss_duration();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(duration).await;
            let _ = this.update(cx, |center, cx| {
                center.dismiss(id, cx);
            });
        })
        .detach();

        for expired_id in overflow_ids {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(EXIT_DURATION).await;
                let _ = this.update(cx, |center, cx| {
                    center.remove(expired_id, cx);
                });
            })
            .detach();
        }

        id
    }

    pub fn dismiss(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.queue.mark_closing(id) {
            return;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(EXIT_DURATION).await;
            let _ = this.update(cx, |center, cx| {
                center.remove(id, cx);
            });
        })
        .detach();
    }

    fn remove(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.queue.remove(id) {
            cx.notify();
        }
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        if self.queue.items.is_empty() {
            return;
        }
        self.queue.clear();
        cx.notify();
    }
}

pub struct NotificationCenterGlobal(pub Entity<NotificationCenter>);

impl Global for NotificationCenterGlobal {}

pub trait NotificationExt {
    fn notification_center(&self) -> Option<Entity<NotificationCenter>>;
    fn send_notification(
        &mut self,
        kind: NotificationType,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    );
    fn dismiss_notification(&mut self, id: u64);
    fn clear_notifications(&mut self);
}

impl NotificationExt for App {
    fn notification_center(&self) -> Option<Entity<NotificationCenter>> {
        self.try_global::<NotificationCenterGlobal>()
            .map(|g| g.0.clone())
    }

    fn send_notification(
        &mut self,
        kind: NotificationType,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) {
        if let Some(center) = self.notification_center() {
            let title = title.into();
            let description = description.into();
            center.update(self, |center, cx| {
                center.push(kind, title, description, cx);
            });
        }
    }

    fn dismiss_notification(&mut self, id: u64) {
        if let Some(center) = self.notification_center() {
            center.update(self, |center, cx| {
                center.dismiss(id, cx);
            });
        }
    }

    fn clear_notifications(&mut self) {
        if let Some(center) = self.notification_center() {
            center.update(self, |center, cx| {
                center.clear(cx);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_push_caps_active_toasts_and_marks_oldest_closing() {
        let mut queue = NotificationQueue::default();
        for idx in 1..=5 {
            let (_, overflow) = queue.push(
                NotificationType::Info,
                format!("Titulo {idx}").into(),
                "Detalle".into(),
            );
            if idx <= MAX_TOASTS {
                assert!(overflow.is_empty());
            } else {
                assert_eq!(overflow, vec![1]);
            }
        }

        let active_count = queue.items.iter().filter(|t| !t.closing).count();
        assert_eq!(active_count, MAX_TOASTS);
        assert!(queue.items[0].closing);
        assert!(!queue.items[4].closing);
    }

    #[test]
    fn queue_dismiss_remove_and_clear_lifecycle() {
        let mut queue = NotificationQueue::default();
        let (id1, _) = queue.push(NotificationType::Success, "Ok".into(), "Guardado".into());
        let (id2, _) = queue.push(NotificationType::Error, "Err".into(), "Falló".into());

        assert!(queue.mark_closing(id1));
        assert!(!queue.mark_closing(id1));
        assert!(queue.items[0].closing);
        assert!(queue.remove(id1));
        assert_eq!(queue.items.len(), 1);
        assert_eq!(queue.items[0].id, id2);

        queue.clear();
        assert!(queue.items.is_empty());
    }
}
