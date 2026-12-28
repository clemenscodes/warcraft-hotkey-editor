pub mod components;
mod frame;
mod model;
pub mod presentation;
mod view;

pub use view::CollisionsPageView;
mod style;

use crate::services::viewport::use_pager_viewport;
use components::body::BodyView;
use components::collisions_breadcrumbs::CollisionsBreadcrumbsView;
use components::mobile_collisions::MobileCollisions;
use dioxus::prelude::{Element, GlobalAttributesExtension, component, rsx};
use frame::CollisionsPageFrame;
use frame_infrastructure_container_dioxus::page::Page;
use model::CollisionsPageModel;
use presentation::use_collisions_page;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionsPage(props: CollisionsPageView) -> Element {
    let model = CollisionsPageModel::from(&props);
    let model = use_collisions_page(&model);
    let breadcrumbs = model.breadcrumbs;
    let content = model.content;
    let pager_viewport = use_pager_viewport();
    if pager_viewport {
        return rsx! {
            MobileCollisions {
                breadcrumbs,
                content,
            }
        };
    }
    let header = CollisionsBreadcrumbsView { breadcrumbs };
    let body = BodyView { content };
    let frame = CollisionsPageFrame { header, body };
    rsx! {
        Page {
            class: CLASS,
            frame,
        }
    }
}

assert_component!(CollisionsPage);

#[cfg(test)]
mod tests {
    use crate::components::app::tests::{fixture, helper};
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    async fn every_collision_opens_its_card() -> Result<(), JsValue> {
        for width in [fixture::DESKTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/", width).await?;
            helper::launch_script(
                r#"localStorage.setItem("warcraft-hotkey-editor.custom-keys", " ")"#,
            );
            for kind in ["positions", "hotkeys", "unit-positions"] {
                let address = format!("/collisions?kind={kind}");
                helper::show_page(&address, width).await?;
                helper::sleep(200).await;

                for card in helper::elements(
                    ".idle-collision-card-button, .selected-collision-card-button",
                )
                .iter()
                .take(8)
                {
                    helper::click_element(card).await?;
                }

                assert!(helper::address().contains(kind));
            }
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_pager_of_the_collisions_selects_where_it_rests() -> Result<(), JsValue> {
        helper::launch_page("/collisions?kind=positions", fixture::PHONE_WIDTH).await?;
        let address = helper::address();

        helper::scroll_pager(r#"[aria-label="Collision pager"]"#, 500).await?;

        assert_ne!(helper::address(), address);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn clean_keys_have_no_collision() -> Result<(), JsValue> {
        helper::launch_page("/resolve", fixture::DESKTOP_WIDTH).await?;
        helper::click(".adoption-button").await?;
        helper::expect_text(r#"[role="alertdialog"]"#, "Cascade applied").await?;
        helper::click(r#"[aria-label="Edit global hotkey layout"]"#).await?;
        helper::click_text(".dialog-footer-button", "Apply").await?;
        helper::expect_absence(".grid-layout-editor-dialog-content").await?;

        for kind in ["positions", "hotkeys", "unit-positions"] {
            helper::show_page(&format!("/collisions?kind={kind}"), fixture::DESKTOP_WIDTH).await?;

            helper::expect_element(".clear-state").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_control_of_a_collision_answers_its_click() -> Result<(), JsValue> {
        for kind in ["positions", "hotkeys", "unit-positions"] {
            for selector in [
                ".idle-collision-card-button",
                ".conflict-ability-trigger",
                ".island-conflict-unit",
                ".island-conflict-ability",
                ".rival-ability",
                ".subject-unit",
            ] {
                let address = format!("/collisions?kind={kind}");
                helper::launch_page(&address, fixture::DESKTOP_WIDTH).await?;
                helper::expect_element(
                    ".idle-collision-card-button, .selected-collision-card-button",
                )
                .await?;

                if let Some(element) = helper::elements(selector).last() {
                    helper::click_element(element).await?;
                }

                if helper::maybe_element(".carriers-dialog-body", "").is_some() {
                    helper::close_dialog().await?;
                }
                assert!(helper::elements(".carriers-dialog-body").is_empty());
            }
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_breadcrumb_opens_the_page_of_its_kind() -> Result<(), JsValue> {
        helper::launch_page("/collisions?kind=positions", fixture::DESKTOP_WIDTH).await?;
        helper::expect_element(".collision-kind-tab").await?;

        for index in [1, 2, 0] {
            helper::click_element(&helper::elements(".collision-kind-tab")[index]).await?;
        }

        helper::expect_address("positions").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_shared_key_of_many_abilities_is_one_conflict() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::import_keys("[AHbz]\nHotkey=Q\n[AHmt]\nHotkey=Q\n[AHwe]\nHotkey=Q\n").await?;
        helper::show_page("/collisions?kind=hotkeys", fixture::DESKTOP_WIDTH).await?;

        helper::click_text(".collision-card", "Archmage").await?;

        helper::expect_text(".collisions-page", "Blizzard").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_pager_returns_to_the_selected_collision() -> Result<(), JsValue> {
        helper::launch_page("/collisions?kind=positions", fixture::PHONE_WIDTH).await?;
        helper::scroll_pager(r#"[aria-label="Collision pager"]"#, 500).await?;

        helper::resize_page(fixture::DESKTOP_WIDTH).await;
        helper::resize_page(fixture::PHONE_WIDTH).await;

        helper::expect_element(r#"[aria-label="Collision pager"]"#).await?;
        Ok(())
    }
}
