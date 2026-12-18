pub mod customers;
pub mod dashboard;
pub mod invoices;
pub mod notifications;
pub mod products;
pub mod users;

use gpui::{App, AppContext as _};

pub use customers::{CachedCustomerDetail, CustomerManager, CustomerManagerExt};
pub use dashboard::{DashboardManager, DashboardManagerExt};
pub use invoices::{InvoiceManager, InvoiceManagerExt, InvoiceStatusFilter};
pub use notifications::{
    NotificationCenter, NotificationCenterGlobal, NotificationExt, NotificationType,
    ToastNotification,
};
pub use products::{ProductManager, ProductManagerExt};
pub use users::{UserManager, UserManagerExt};

pub fn init(cx: &mut App) {
    cx.set_global(CustomerManager::default());
    cx.set_global(DashboardManager::default());
    cx.set_global(InvoiceManager::default());
    cx.set_global(ProductManager::default());
    cx.set_global(UserManager::default());
    let center = cx.new(NotificationCenter::new);
    cx.set_global(NotificationCenterGlobal(center));
}
