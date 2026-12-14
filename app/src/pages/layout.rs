use gpui_kit::component::TitleBar;
use gpui_pages::prelude::*;

pub(crate) struct RootLayout(AnyView);

impl PageLayout for RootLayout {
    fn new(child: AnyView, _: &mut Context<Self>) -> Self {
        Self(child)
    }

    fn set_child(&mut self, child: AnyView) {
        self.0 = child;
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = router(window, cx)
            .and_then(|manager| manager.read(cx).current_title(cx))
            .unwrap_or_else(|| "App".into());

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(TitleBar::new().child(div().text_sm().child(title)))
            .child(div().flex_1().min_h_0().child(self.0.clone()))
    }
}
