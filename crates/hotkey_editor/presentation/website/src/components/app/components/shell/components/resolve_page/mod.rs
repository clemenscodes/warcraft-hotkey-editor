pub mod components;
mod data;
mod model;
pub mod presentation;
mod view;

pub use view::ResolvePageView;

use crate::components::app::components::shell::components::clear_state::ClearState;
use components::mobile_resolver::MobileResolver;
use dioxus::prelude::{Element, component, rsx};
use model::ResolvePageModel;
use presentation::{ResolvePagePresentation, ResolvePlanPresentation, use_resolve_page};
use tw_macro::assert_component;

#[component]
pub fn ResolvePage(props: ResolvePageView) -> Element {
    let model = ResolvePageModel::from(&props);
    let plan = match use_resolve_page(&model) {
        ResolvePagePresentation::Clear => {
            return rsx! {
                ClearState {
                    text: data::CLEAR_TEXT,
                }
            };
        }
        ResolvePagePresentation::Plan(plan) => *plan,
    };
    let ResolvePlanPresentation {
        moves_text,
        unresolved_count,
        adoption_state,
        adoption_handler,
        breadcrumbs,
        section,
        obstacles,
    } = plan;
    rsx! {
        MobileResolver {
            moves_text,
            unresolved_count,
            adoption_state,
            adoption_handler,
            breadcrumbs,
            section,
            obstacles,
        }
    }
}

assert_component!(ResolvePage);

#[cfg(test)]
mod tests {
    use crate::components::app::tests::{fixture, helper};
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    async fn an_adoption_applies_the_plan() -> Result<(), JsValue> {
        for width in [fixture::DESKTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/resolve", width).await?;
            let keys = helper::stored_text(fixture::KEYS_ENTRY);
            for tab in helper::elements(".section-navigation button") {
                helper::click_element(&tab).await?;
            }

            helper::click(".adoption-button").await?;

            helper::expect_text(r#"[role="alertdialog"]"#, "Cascade applied").await?;
            assert_ne!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_ability_of_the_plan_names_its_carriers() -> Result<(), JsValue> {
        helper::launch_page("/resolve", fixture::DESKTOP_WIDTH).await?;

        helper::click(".ability-icon:not([disabled])").await?;

        helper::expect_element(".carriers-dialog-body .carrier-card").await?;
        helper::close_dialog().await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_pager_of_the_plan_scrolls_through_its_moves() -> Result<(), JsValue> {
        for width in [fixture::DESKTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/resolve", width).await?;

            helper::scroll_pager(r#"[aria-label="Resolve pager"]"#, 500).await?;

            helper::expect_element(".move-card").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_unit_of_the_plan_opens_in_the_editor() -> Result<(), JsValue> {
        helper::launch_page("/resolve", fixture::PHONE_WIDTH).await?;

        helper::click(".fight-column button").await?;

        helper::expect_address("unit=").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_carrier_of_an_ability_opens_in_the_editor() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::click(".resolve-button").await?;
        helper::click(".ability-icon:not([disabled])").await?;

        helper::click(".carriers-dialog-body .carrier-card").await?;

        helper::expect_address("unit=").await?;
        Ok(())
    }
}
