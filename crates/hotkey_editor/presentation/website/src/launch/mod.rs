use crate::components::app::App;
use crate::services::editor::model::load_model;
use dioxus::prelude::LaunchBuilder;

pub fn launch_editor() {
    LaunchBuilder::new()
        .with_context_provider(|| Box::new(load_model()))
        .launch(App);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::app::tests::helper;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    async fn the_editor_starts_in_its_page() -> Result<(), JsValue> {
        helper::launch_script(
            r#"{
                document.getElementById("page")?.remove();
                document.getElementById("main")?.remove();
                const page = document.createElement("div");
                page.id = "main";
                document.body.append(page);
                history.replaceState(null, "", "/");
            }"#,
        );

        launch_editor();

        helper::expect_element("#main button").await?;
        helper::launch_script(r#"document.getElementById("main").remove()"#);
        Ok(())
    }
}
