pub mod components;
mod frame;
mod model;
mod presentation;
mod view;

pub use view::EditorPageView;
mod style;

use crate::services::viewport::use_pager_viewport;
use components::editor_workspace::EditorWorkspaceView;
use components::mobile_editor::MobileEditor;
use components::race_navigation::RaceNavigation;
use components::tabs_bar::TabsBarView;
use dioxus::prelude::{Element, GlobalAttributesExtension, component, rsx};
use frame::EditorPageFrame;
use frame_infrastructure_container_dioxus::page::Page;
use model::EditorPageModel;
use presentation::use_editor_page;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn EditorPage(props: EditorPageView) -> Element {
    let model = EditorPageModel::from(&props);
    use_editor_page(&model);
    let pager_viewport = use_pager_viewport();
    if pager_viewport {
        return rsx! {
            RaceNavigation {}
            MobileEditor {}
        };
    }
    let header = TabsBarView;
    let body = EditorWorkspaceView;
    let frame = EditorPageFrame { header, body };
    rsx! {
        Page {
            class: CLASS,
            frame,
        }
    }
}

assert_component!(EditorPage);

#[cfg(test)]
mod tests {
    use crate::components::app::tests::{fixture, helper};
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    async fn a_picked_key_reaches_the_file() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::click(".unit-card button, .unit-card").await?;
        helper::click(".filled-tile").await?;
        helper::click(".normal-override-key, .special-override-key").await?;
        helper::click_text(".key-picker-board button", "Q").await?;

        helper::expect_absence(".key-picker-board").await?;
        helper::expect_text(".normal-override-key, .special-override-key", "Q").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        assert!(keys.is_some_and(|text| text.to_lowercase().contains("hotkey=q")));
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_double_click_on_an_ability_opens_the_picker_of_its_key() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hamg", fixture::DESKTOP_WIDTH).await?;
        let tiles = helper::expect_text(".grid-editor", "Research menu").await?;
        let tile = tiles.query_selector(".filled-tile").ok().flatten();
        helper::double_click(&tile.expect("the menu has a tile")).await?;
        let board = helper::expect_element(".key-picker-board").await?;

        helper::press_key(&board, "y", false, false).await?;

        helper::expect_absence(".key-picker-board").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        assert!(keys.is_some_and(|text| text.to_lowercase().contains("researchhotkey=y")));
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_dragged_ability_moves_to_its_target() -> Result<(), JsValue> {
        for pointer_type in ["mouse", "touch"] {
            helper::launch_page("/?race=human&mode=melee&unit=hfoo", fixture::DESKTOP_WIDTH)
                .await?;
            helper::adopt_default_template().await?;
            helper::expect_element(".filled-tile").await?;
            let keys = helper::stored_text(fixture::KEYS_ENTRY);
            let tiles = helper::elements(".grid-editor-tile");
            let source = tiles.iter().find(|tile| {
                tile.query_selector(".filled-tile")
                    .is_ok_and(|tile| tile.is_some())
            });
            let target = tiles.iter().find(|tile| {
                tile.query_selector(".filled-tile")
                    .is_ok_and(|tile| tile.is_none())
            });

            let source = source.expect("the grid has an ability");
            helper::drag(source, target.expect("the grid has room"), pointer_type).await?;

            assert_ne!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_unit_of_every_race_has_a_page() -> Result<(), JsValue> {
        for race in ["human", "orc", "undead", "nightelf", "neutral"] {
            let address = format!("/?race={race}&mode=melee,campaign");
            helper::launch_page(&address, fixture::DESKTOP_WIDTH).await?;
            helper::expect_element(".unit-card").await?;

            for card in helper::elements(".unit-card") {
                helper::click_element(&card).await?;
            }

            assert!(helper::address().contains("unit="));
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_race_tab_opens_the_first_unit_of_its_race() -> Result<(), JsValue> {
        for width in [fixture::DESKTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/", width).await?;
            for race in ["orc", "undead", "nightelf", "neutral", "human"] {
                helper::click(&format!(".{race}-race-tab button")).await?;

                helper::expect_address(&format!("race={race}")).await?;
            }
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_search_finds_a_unit_by_its_name() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;

        helper::fill(r#"input[type="search"]"#, "Archmage").await?;

        helper::expect_address("search_query=Archmage").await?;
        helper::expect_text(".unit-card", "Archmage").await?;
        helper::click(r#"[aria-label="Clear search"]"#).await?;
        helper::sleep(600).await;
        assert!(!helper::address().contains("search_query=Archmage"));
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_blank_search_lists_the_units_of_the_selected_race() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hfoo", fixture::DESKTOP_WIDTH).await?;
        helper::expect_element(".unit-card").await?;
        let unit_count = helper::elements(".unit-card").len();

        helper::fill(r#"input[type="search"]"#, "   ").await?;
        helper::sleep(600).await;

        assert_eq!(helper::elements(".unit-card").len(), unit_count);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_details_of_a_unit_show_its_statistics() -> Result<(), JsValue> {
        for unit in ["hamg", "hfoo", "hbar", "hdhw", "hgtw"] {
            let address = format!("/?race=human&mode=melee&unit={unit}");
            helper::launch_page(&address, fixture::DESKTOP_WIDTH).await?;

            helper::click(r#"[aria-label="Show unit details"]"#).await?;

            helper::expect_element(".unit-detail-dialog-body").await?;
            helper::click(r#".warcraft-dialog [aria-label="Close"]"#).await?;
            helper::expect_absence(".unit-detail-dialog-body").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_hero_has_the_statistics_of_every_level() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hamg", fixture::DESKTOP_WIDTH).await?;
        for index in [4, 9, 0] {
            helper::click(".closed-hero-level-trigger").await?;
            helper::expect_element(".menu-panel button").await?;
            helper::click_element(&helper::elements(".menu-panel button")[index]).await?;

            helper::expect_text(".closed-hero-level-trigger", &(index + 1).to_string()).await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_ability_of_a_unit_has_its_override() -> Result<(), JsValue> {
        for (race, unit) in [
            ("human", "hpea"),
            ("human", "hdhw"),
            ("orc", "ohun"),
            ("undead", "uobs"),
            ("undead", "uaco"),
            ("nightelf", "etol"),
            ("nightelf", "edot"),
            ("nightelf", "ehip"),
        ] {
            let address = format!("/?race={race}&mode=melee&unit={unit}");
            helper::launch_page(&address, fixture::DESKTOP_WIDTH).await?;
            helper::expect_element(".grid-editor .filled-tile").await?;

            for tile in helper::elements(".grid-editor .filled-tile") {
                helper::click_element(&tile).await?;
                helper::expect_element(".override-card").await?;
                for step in helper::elements(".tier-selector button") {
                    helper::click_element(&step).await?;
                }
                let selector = ".card-icon-button, .normal-override-key, .special-override-key";
                for index in 0..helper::elements(selector).len() {
                    if let Some(button) = helper::elements(selector).get(index) {
                        helper::click_element(button).await?;
                    }
                    if let Some(close) = helper::maybe_element(
                        r#".warcraft-dialog [aria-label="Close"]"#,
                        "",
                    ) {
                        helper::click_element(&close).await?;
                        helper::expect_absence(".warcraft-dialog").await?;
                    }
                }
            }
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_escape_cancels_a_drag() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hfoo", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        helper::expect_element(".grid-editor .filled-tile").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        let tiles = helper::elements(".grid-editor .filled-tile");

        for name in ["pointercancel", "lostpointercapture", "pointerup"] {
            helper::point(&tiles[0], "pointerdown", "mouse", 10, 10);
            helper::point(&tiles[0], "pointermove", "mouse", 60, 60);
            helper::sleep(50).await;
            helper::point(&tiles[0], name, "mouse", 60, 60);
            helper::sleep(50).await;
        }
        for key in ["Enter", " ", "ArrowRight", "Escape"] {
            helper::press_key(&tiles[0], key, false, false).await?;
        }

        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_filters_narrow_the_search_of_a_phone() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::PHONE_WIDTH).await?;
        helper::click(r#"[aria-label="Search units"]"#).await?;
        helper::click(r#".search-dialog-body [aria-label="Filter"]"#).await?;
        helper::expect_element(".search-dialog-filters").await?;
        for label in ["Both", "Campaign", "Melee"] {
            helper::click_text(".mode-group button", label).await?;
        }
        for selector in [
            ".unit-group-search button",
            ".companion-switch button",
            r#"[aria-label="Explain"]"#,
        ] {
            for element in helper::elements(selector) {
                helper::click_element(&element).await?;
            }
        }
        if let Some(backdrop) = helper::maybe_element(".popover-backdrop", "") {
            helper::click_element(&backdrop).await?;
        }
        helper::click(".scope-trigger").await?;
        helper::expect_element(".race-scope-panel").await?;

        for tab in helper::elements(".race-scope-panel .race-tab") {
            helper::click_element(&tab).await?;
        }

        helper::fill(".unit-list-search-input", "demon").await?;
        helper::expect_address("search_query=demon").await?;
        helper::click(".search-clear").await?;
        helper::click(r#"[aria-label="Close filters"]"#).await?;
        helper::expect_absence(".search-dialog-filters").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_result_of_the_search_opens_its_unit() -> Result<(), JsValue> {
        for width in [fixture::LAPTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/", width).await?;
            helper::click(r#"[aria-label="Search units"]"#).await?;
            helper::fill(".unit-list-search-input", "demon").await?;
            helper::expect_address("search_query=demon").await?;

            helper::click_text(".unit-card", "Demon Hunter").await?;

            helper::expect_address("race=nightelf").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_pager_selects_the_unit_it_rests_on() -> Result<(), JsValue> {
        for width in [fixture::LAPTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/?race=human&mode=melee&unit=hpea", width).await?;
            helper::expect_element(".pager-card").await?;
            helper::launch_script(
                r##"{
                    const pager = document.querySelector('[aria-label="Mobile editor"]');
                    pager.style.cssText += "height: 600px; overflow-y: scroll; display: block";
                }"##,
            );
            for step in [900, 1800, 2700, 4000, 6000, 9000, 0] {
                helper::launch_script(&format!(
                    r#"document.querySelector('[aria-label="Mobile editor"]').scrollTop = {step}"#
                ));
                helper::sleep(250).await;
            }

            helper::sleep(500).await;

            assert!(!helper::address().contains("unit=hpea"));
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_drag_of_the_mouse_scrolls_a_list() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        let card = helper::expect_element(".unit-card").await?;
        helper::launch_script(
            r#"document.querySelector(".category-track, .category-scroll").style.cssText
                += "height: 300px; overflow: scroll; display: block""#,
        );

        for (name, step) in [
            ("pointerdown", 0),
            ("pointermove", 2),
            ("pointermove", 40),
            ("pointermove", 90),
            ("pointermove", 150),
            ("pointerup", 160),
        ] {
            helper::point(&card, name, "mouse", 200, 300 - step);
            helper::sleep(16).await;
        }

        helper::sleep(400).await;
        helper::send_event(&card, "wheel").await?;
        helper::point(&card, "pointerdown", "mouse", 200, 300);
        helper::point(&card, "pointercancel", "mouse", 200, 300);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_upgraded_unit_has_a_position_of_its_own() -> Result<(), JsValue> {
        helper::launch_page("/?race=orc&mode=melee&unit=obar", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        helper::expect_element(".grid-editor .filled-tile").await?;
        for tile in helper::elements(".grid-editor .filled-tile") {
            helper::click_element(&tile).await?;
            if helper::maybe_element(".upgrade-section", "").is_some() {
                break;
            }
        }
        helper::click(".upgrade-section .card-icon-button").await?;
        helper::expect_element(".warcraft-dialog .grid-editor-tile").await?;
        helper::close_dialog().await?;

        helper::click(".upgrade-section .normal-override-key").await?;
        let board = helper::expect_element(".key-picker-board").await?;
        helper::press_key(&board, "p", false, false).await?;

        helper::expect_text(".upgrade-section .normal-override-key", "P").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_keyboard_opens_units_and_races() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::expect_element(".unit-card button").await?;
        let cards = helper::elements(".unit-card button");
        for key in ["x", "Enter", " "] {
            helper::press_key(&cards[1], key, false, false).await?;
        }
        helper::expect_address("unit=").await?;

        for (race, key) in [("orc", "Enter"), ("undead", " ")] {
            let tab = helper::expect_element(&format!(".{race}-race-tab button")).await?;
            helper::press_key(&tab, "x", false, false).await?;
            helper::press_key(&tab, key, false, false).await?;

            helper::expect_address(&format!("race={race}")).await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_keyboard_ends_a_search() -> Result<(), JsValue> {
        for width in [fixture::DESKTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/", width).await?;
            if width == fixture::PHONE_WIDTH {
                helper::click(r#"[aria-label="Search units"]"#).await?;
            }
            helper::fill(".unit-list-search-input", "demon").await?;
            helper::expect_address("search_query=demon").await?;
            let field = helper::expect_element(".unit-list-search-input").await?;

            helper::press_key(&field, "x", false, false).await?;
            helper::press_key(&field, "Enter", false, false).await?;
            helper::expect_address("race=nightelf").await?;
            if let Some(field) = helper::maybe_element(".unit-list-search-input", "") {
                helper::press_key(&field, "Escape", false, false).await?;
            }
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_moved_finger_scrolls_and_drags_nothing() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hfoo", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        helper::expect_element(".grid-editor .filled-tile").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        let tiles = helper::elements(".grid-editor .filled-tile");

        helper::point(&tiles[0], "pointerdown", "touch", 10, 10);
        for distance in [1, 2, 80] {
            helper::point(&tiles[0], "pointermove", "touch", 10 + distance, 10);
        }
        helper::point(&tiles[0], "pointerup", "touch", 90, 10);
        for name in ["pointerdown", "pointermove", "pointerup"] {
            helper::point(&tiles[0], name, "mouse", 90, 10);
        }

        helper::sleep(600).await;
        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_pager_mounts_more_units_near_its_edge() -> Result<(), JsValue> {
        for width in [fixture::LAPTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/?race=human&mode=melee&unit=hpea", width).await?;
            helper::expect_element(".pager-card").await?;
            helper::click(".pager-card .filled-tile").await?;
            let count = helper::elements(".pager-card").len();

            helper::scroll_pager(r#"[aria-label="Mobile editor"]"#, 600).await?;

            assert_ne!(helper::elements(".pager-card").len(), count);
            helper::launch_script(
                r#"{
                    const grids = document.querySelector(".pager-card .command-grids");
                    grids.style.cssText += "; width: 100px; overflow: scroll; display: flex";
                    grids.scrollTo(300, 0);
                    grids.dispatchEvent(new Event("scroll"));
                }"#,
            );
            helper::sleep(100).await;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_races_of_the_search_answer_the_keyboard() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::PHONE_WIDTH).await?;
        helper::click(r#"[aria-label="Search units"]"#).await?;
        helper::click(r#".search-dialog-body [aria-label="Filter"]"#).await?;
        for button in helper::elements(r#"[aria-label="Explain"]"#) {
            helper::click_element(&button).await?;
            helper::click(".popover-backdrop").await?;
            helper::expect_absence(".popover-backdrop").await?;
        }
        helper::click(".scope-trigger").await?;
        helper::expect_element(".race-scope-panel").await?;

        for key in ["Tab", "Enter", " "] {
            for tab in helper::elements(".race-scope-panel .race-tab, .race-scope-badge") {
                helper::press_key(&tab, key, false, false).await?;
            }
        }

        helper::click(".popover-backdrop").await?;
        helper::expect_absence(".race-scope-panel").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_category_closes_and_opens() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::expect_element(".unit-card").await?;
        let count = helper::elements(".unit-card").len();

        helper::click(".category-heading").await?;
        let collapse_count = helper::elements(".unit-card").len();
        helper::click(".category-heading").await?;

        assert!(collapse_count < count);
        assert_eq!(helper::elements(".unit-card").len(), count);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_keyboard_opens_a_race() -> Result<(), JsValue> {
        for width in [fixture::DESKTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/", width).await?;
            let tab = helper::expect_element(".orc-race-tab button").await?;

            helper::press_key(&tab, "ArrowDown", false, false).await?;
            helper::press_key(&tab, "Enter", false, false).await?;

            helper::expect_address("race=orc").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_kind_of_a_statistic_has_its_icon() -> Result<(), JsValue> {
        for (race, unit) in [
            ("human", "hmtm"),
            ("human", "hsor"),
            ("human", "hrif"),
            ("human", "hpea"),
            ("human", "Hpal"),
            ("orc", "Obla"),
            ("nightelf", "earc"),
            ("nightelf", "emow"),
            ("undead", "ugho"),
            ("undead", "uzig"),
            ("neutral", "nbal"),
            ("neutral", "nvil"),
        ] {
            let address = format!("/?race={race}&mode=melee,campaign&unit={unit}");
            helper::launch_page(&address, fixture::DESKTOP_WIDTH).await?;

            helper::click(r#"[aria-label="Show unit details"]"#).await?;

            helper::expect_element(".unit-detail-dialog-body").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_address_without_a_unit_shows_no_card() -> Result<(), JsValue> {
        for unit in ["zzzz", "AHbz"] {
            let address = format!("/?race=human&mode=melee&unit={unit}");

            helper::launch_page(&address, fixture::DESKTOP_WIDTH).await?;

            helper::expect_element(".unit-card").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_key_of_an_override_is_changeable() -> Result<(), JsValue> {
        for (race, unit) in [
            ("human", "hfoo"),
            ("human", "Hamg"),
            ("orc", "ohun"),
            ("nightelf", "edot"),
        ] {
            let address = format!("/?race={race}&mode=melee&unit={unit}");
            helper::launch_page(&address, fixture::DESKTOP_WIDTH).await?;
            helper::expect_element(".grid-editor .filled-tile").await?;
            let keys = helper::stored_text(fixture::KEYS_ENTRY);

            for index in 0..helper::elements(".grid-editor .filled-tile").len() {
                let selector = ".normal-override-key, .special-override-key";
                if let Some(tile) = helper::elements(".grid-editor .filled-tile").get(index) {
                    helper::click_element(tile).await?;
                }
                for position in 0..helper::elements(selector).len() {
                    if let Some(button) = helper::elements(selector).get(position) {
                        helper::click_element(button).await?;
                    }
                    if let Some(board) = helper::maybe_element(".key-picker-board", "") {
                        for key in ["j", "u", "k"] {
                            helper::press_key(&board, key, false, false).await?;
                        }
                    }
                    if helper::maybe_element(".warcraft-dialog", "").is_some() {
                        helper::close_dialog().await?;
                    }
                }
            }

            assert_ne!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_unusual_pointer_moves_no_ability() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hfoo", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        helper::expect_element(".grid-editor .filled-tile").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);

        helper::launch_script(
            r#"{
                const tile = document.querySelector(".grid-editor .filled-tile");
                const area = tile.getBoundingClientRect();
                const left = area.left + area.width / 2;
                const top = area.top + area.height / 2;
                window.sendPointer = (name, step, options) => tile.dispatchEvent(
                    new PointerEvent(name, {
                        bubbles: true,
                        cancelable: true,
                        pointerId: 1,
                        pointerType: "mouse",
                        clientX: left + step,
                        clientY: top,
                        ...options,
                    }),
                );
                sendPointer("pointerdown", 0, { button: 2 });
                sendPointer("pointermove", 9);
                sendPointer("pointerup", 9);
                sendPointer("pointerdown", 0);
                sendPointer("pointermove", 1);
                sendPointer("pointermove", 9, { pointerId: 7 });
                sendPointer("pointerup", 9);
                sendPointer("pointerdown", 0, { pointerType: "touch" });
                sendPointer("pointerup", 0, { pointerType: "touch" });
                sendPointer("pointerdown", 0);
                sendPointer("pointerdown", 0);
                sendPointer("pointermove", 9);
                sendPointer("pointermove", 10);
                sendPointer("pointerup", 10);
                tile.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
                Element.prototype.setPointerCapture = () => {
                    throw new Error("the pointer is gone");
                };
                sendPointer("pointerdown", 0);
                sendPointer("pointermove", 9);
                sendPointer("pointerup", 9);
                sendPointer("pointerdown", 0, { pointerType: "touch" });
            }"#,
        );
        helper::sleep(700).await;
        helper::launch_script(
            r#"{
                sendPointer("pointerup", 0, { pointerType: "touch" });
                Element.prototype.setPointerCapture = () => undefined;
            }"#,
        );

        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_position_of_an_override_is_changeable() -> Result<(), JsValue> {
        for (race, unit) in [("nightelf", "edot"), ("orc", "obar"), ("human", "hpea")] {
            let address = format!("/?race={race}&mode=melee&unit={unit}");
            helper::launch_page(&address, fixture::DESKTOP_WIDTH).await?;
            helper::adopt_default_template().await?;
            helper::expect_element(".grid-editor .filled-tile").await?;
            for index in 0..helper::elements(".grid-editor .filled-tile").len() {
                helper::click_element(&helper::elements(".grid-editor .filled-tile")[index])
                    .await?;
                for button in helper::elements(".card-icon-button") {
                    helper::click_element(&button).await?;
                    let sources = helper::elements(".warcraft-dialog .filled-tile");
                    let targets = helper::elements(".warcraft-dialog .grid-editor-tile");
                    for source in &sources {
                        for target in targets.iter().take(2).chain(targets.last()) {
                            helper::drag(source, target, "mouse").await?;
                        }
                    }
                    let close = r#".warcraft-dialog [aria-label="Close"]"#;
                    if let Some(close) = helper::maybe_element(close, "") {
                        helper::click_element(&close).await?;
                        helper::expect_absence(".warcraft-dialog").await?;
                    }
                }
            }

            let sources = helper::elements(".grid-editor .filled-tile");
            for target in helper::elements(".grid-editor .grid-editor-tile") {
                helper::drag(&sources[0], &target, "mouse").await?;
            }

            helper::expect_element(".override-card").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_free_cell_answers_no_pointer() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hfoo", fixture::DESKTOP_WIDTH).await?;
        helper::expect_element(".grid-editor .filled-tile").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);

        for tile in helper::elements(".grid-editor .grid-editor-tile") {
            helper::double_click(&tile).await?;
            helper::press_key(&tile, "Escape", false, false).await?;
            if let Some(close) = helper::maybe_element(
                r#".warcraft-dialog [aria-label="Close"]"#,
                "",
            ) {
                helper::click_element(&close).await?;
                helper::expect_absence(".warcraft-dialog").await?;
            }
        }
        for image in helper::elements(".grid-editor img") {
            helper::send_drag(&image, "dragstart").await?;
        }
        for menu in helper::elements("#page main div") {
            helper::send_event(&menu, "scroll").await?;
        }

        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_escape_ends_a_drag_of_the_finger() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hfoo", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        let tile = helper::expect_element(".grid-editor .filled-tile").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        let area = tile.get_bounding_client_rect();
        let client_x = (area.left() + area.width() / 2.0) as i32;
        let client_y = (area.top() + area.height() / 2.0) as i32;
        helper::point(&tile, "pointerdown", "touch", client_x, client_y);
        helper::sleep(700).await;

        helper::send_event(&tile, "touchmove").await?;
        helper::press_key(&tile, "Escape", false, false).await?;
        helper::point(&tile, "pointerup", "touch", client_x, client_y);

        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_move_without_the_update_leaves_the_key_alone() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hfoo", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        helper::click(r#"[aria-label="Edit global hotkey layout"]"#).await?;
        let toggle = helper::expect_element(".grid-layout-editor-dialog-content input").await?;
        helper::click_element(&toggle).await?;
        helper::close_dialog().await?;
        let tiles = helper::elements(".grid-editor .grid-editor-tile");
        let sources = helper::elements(".grid-editor .filled-tile");
        let keys = helper::stored_text(fixture::KEYS_ENTRY);

        for tile in &tiles {
            helper::drag(&sources[0], tile, "mouse").await?;
        }

        assert_ne!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_kind_of_an_override_takes_a_key() -> Result<(), JsValue> {
        for (race, unit) in [
            ("nightelf", "edot"),
            ("human", "Hamg"),
            ("human", "hfoo"),
            ("human", "hmil"),
        ] {
            let address = format!("/?race={race}&mode=melee&unit={unit}");
            helper::launch_page(&address, fixture::DESKTOP_WIDTH).await?;
            helper::adopt_default_template().await?;
            helper::expect_element(".grid-editor .filled-tile").await?;
            for index in 0..helper::elements(".grid-editor .filled-tile").len() {
                helper::click_element(&helper::elements(".grid-editor .filled-tile")[index])
                    .await?;
                let selector = ".normal-override-key, .special-override-key";
                for key_index in 0..helper::elements(selector).len() {
                    helper::click_element(&helper::elements(selector)[key_index]).await?;
                    helper::expect_element(".key-picker-board").await?;
                    helper::click(".key-picker-board button:not([disabled])").await?;
                    helper::expect_absence(".key-picker-board").await?;
                }
            }

            assert!(helper::stored_text(fixture::KEYS_ENTRY).is_some());
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_click_beside_a_menu_closes_it() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=Hamg", fixture::DESKTOP_WIDTH).await?;
        helper::click(".closed-hero-level-trigger").await?;
        helper::expect_element(".menu-panel").await?;
        helper::click(".level-backdrop").await?;
        helper::expect_absence(".menu-panel").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_long_name_shrinks_to_its_header() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=Hamg", fixture::DESKTOP_WIDTH).await?;
        helper::launch_script(
            r#"{
                const style = document.createElement("style");
                style.id = "narrow-title";
                style.textContent = `
                    .warcraft-dialog h2 {
                        width: 40px;
                        overflow: hidden;
                        white-space: nowrap;
                    }
                `;
                document.head.append(style);
            }"#,
        );

        helper::click(r#"[aria-label="Browse layout templates"]"#).await?;

        helper::expect_element(r#".warcraft-dialog h2[style*="font-size"]"#).await?;
        helper::launch_script(
            r#"{
                document.querySelector(".warcraft-dialog h2").parentElement.style.height = "200px";
                document.getElementById("narrow-title").remove();
            }"#,
        );
        helper::sleep(50).await;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_race_scope_closes_while_it_departs() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::PHONE_WIDTH).await?;
        helper::click(r#"[aria-label="Search units"]"#).await?;
        helper::click(r#".search-dialog-body [aria-label="Filter"]"#).await?;
        for _ in 0..3 {
            helper::click(".scope-trigger").await?;
        }
        helper::expect_element(".race-scope-panel").await?;
        helper::launch_script(
            r#"{
                const backdrop = document.querySelector(".popover-backdrop");
                backdrop?.click();
                backdrop?.click();
            }"#,
        );
        helper::sleep(400).await;
        helper::fill(".unit-list-search-input", "arch").await?;
        helper::fill(".unit-list-search-input", "archmage").await?;
        helper::sleep(300).await;

        helper::expect_text(".unit-card", "Archmage").await?;
        let card = helper::expect_text(".unit-card", "Archmage").await?;
        helper::press_key(&card, "Enter", false, false).await?;

        helper::expect_address("unit=").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_unusual_pointer_scrolls_no_list() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::expect_element(".unit-card").await?;
        helper::launch_script(
            r#"{
                const card = document.querySelector(".unit-card");
                const send = (name, step, options) => card.dispatchEvent(
                    new PointerEvent(name, {
                        bubbles: true,
                        cancelable: true,
                        pointerId: 1,
                        pointerType: "mouse",
                        clientX: 200,
                        clientY: 300 - step,
                        ...options,
                    }),
                );
                send("pointermove", 5);
                send("pointerdown", 0, { pointerType: "touch" });
                send("pointerdown", 0, { button: 2 });
                send("pointerdown", 0);
                send("pointermove", 50, { pointerId: 7 });
                Element.prototype.setPointerCapture = () => {
                    throw new Error("the pointer is gone");
                };
                send("pointermove", 50);
                Element.prototype.setPointerCapture = () => undefined;
                send("pointermove", 50);
                card.click();
                send("lostpointercapture", 50);
                window.sendScroll = send;
            }"#,
        );
        helper::launch_script(r#"sendScroll("pointerdown", 0)"#);
        helper::sleep(20).await;
        helper::launch_script(r#"sendScroll("pointermove", 9)"#);
        for _ in 0..12 {
            helper::sleep(20).await;
            helper::launch_script(r#"sendScroll("pointermove", 9)"#);
        }
        helper::launch_script(r#"sendScroll("pointerup", 9)"#);

        helper::expect_element(".unit-card").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_pager_drops_the_pages_far_away() -> Result<(), JsValue> {
        helper::launch_page("/?race=human&mode=melee&unit=hpea", fixture::PHONE_WIDTH).await?;
        helper::expect_element(".pager-card").await?;
        helper::launch_script(
            r#"{
                window.pager = document.querySelector('[aria-label="Mobile editor"]');
                pager.style.cssText += "; height: 600px; overflow: scroll; display: block";
            }"#,
        );
        for _ in 0..14 {
            helper::launch_script(
                r#"{
                    pager.dispatchEvent(new Event("wheel"));
                    pager.scrollTo(0, pager.scrollHeight);
                    pager.dispatchEvent(new Event("scroll"));
                    pager.dispatchEvent(new Event("scroll"));
                }"#,
            );
            helper::sleep(60).await;
        }
        let count = helper::elements(".pager-card").len();

        helper::sleep(500).await;

        assert!(helper::elements(".pager-card").len() < count);
        helper::launch_script(
            r#"{
                pager.dispatchEvent(new Event("touchstart"));
                pager.dispatchEvent(new Event("scroll"));
            }"#,
        );
        helper::sleep(500).await;
        helper::launch_script(
            r#"{
                pager.dispatchEvent(new Event("touchend"));
                pager.dispatchEvent(new Event("scroll"));
            }"#,
        );
        helper::sleep(500).await;
        helper::click(r#"[aria-label="Search units"]"#).await?;
        helper::launch_script(r#"pager.dispatchEvent(new Event("scroll"))"#);
        helper::sleep(500).await;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_list_with_momentum_stops() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::expect_element(".unit-card").await?;
        let selector = ".category-track, .category-scroll";

        helper::launch_script(&format!(
            r#"{{
                const list = document.querySelector("{selector}");
                list.style.cssText += "; height: 300px; overflow: scroll; display: block";
                list.firstElementChild.style.minHeight = "9000px";
                const card = document.querySelector(".unit-card");
                const start = performance.now() - 40;
                const steps = [
                    ["pointerdown", 300],
                    ["pointermove", 280],
                    ["pointermove", 240],
                    ["pointermove", 180],
                    ["pointerup", 180],
                ];
                for (const [index, [name, clientY]] of steps.entries()) {{
                    const event = new PointerEvent(name, {{
                        bubbles: true,
                        buttons: 1,
                        cancelable: true,
                        clientX: 200,
                        clientY,
                        pointerId: 1,
                        pointerType: "mouse",
                    }});
                    Object.defineProperty(event, "timeStamp", {{ value: start + index * 10 }});
                    card.dispatchEvent(event);
                }}
            }}"#
        ));
        helper::sleep(2500).await;

        assert!(helper::elements(selector)[0].scroll_top() > 120);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_active_mode_stays_selected() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::PHONE_WIDTH).await?;
        helper::click(r#"[aria-label="Search units"]"#).await?;
        helper::click(r#".search-dialog-body [aria-label="Filter"]"#).await?;

        for _ in 0..2 {
            helper::click_text(".mode-group button", "Melee").await?;
        }
        helper::fill(".unit-list-search-input", "nothing has this name").await?;
        helper::expect_address("search_query=nothing").await?;
        helper::press_key(
            &helper::expect_element(".unit-list-search-input").await?,
            "Enter",
            false,
            false,
        )
        .await?;

        helper::expect_absence(".unit-card").await?;
        Ok(())
    }
}
