pub mod customers;

use gpui::App;

pub use customers::{CachedCustomerDetail, CustomerManager, CustomerManagerExt};

pub fn init(cx: &mut App) {
    cx.set_global(CustomerManager::default());
}
