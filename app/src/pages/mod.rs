use crate::api::ApiExt;
use gpui_pages::prelude::*;

pub struct HomePage {
    test: String,
}

impl Page for HomePage {
    fn new(cx: &mut Context<Self>) -> Self {
        let api = cx.api();
        cx.spawn(async move |this, cx| {
            let text = match api.get("/").await {
                Ok(res) => res.text().unwrap_or_default(),
                Err(err) => format!("Error: {err}"),
            };

            let _ = this.update(cx, |page, cx| {
                page.test = text;
                cx.notify();
            });
        })
        .detach();

        Self {
            test: "Not in server".into(),
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("E-Commerce")
    }

    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.test.clone())
    }
}
