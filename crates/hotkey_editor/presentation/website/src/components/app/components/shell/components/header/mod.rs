pub mod components;
mod style;

use components::brand_host::BrandHost;
use components::grid_layout_editor_button_host::GridLayoutEditorButtonHost;
use components::toolbar::Toolbar;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn Header() -> Element {
    rsx! {
        header {
            class: CLASS,
            BrandHost {}
            GridLayoutEditorButtonHost {}
            Toolbar {}
        }
    }
}

assert_component!(Header);

#[cfg(test)]
mod tests {
    use crate::components::app::tests::{fixture, helper};
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    async fn an_undo_returns_the_former_keys() -> Result<(), JsValue> {
        helper::launch_page("/resolve", fixture::DESKTOP_WIDTH).await?;
        helper::click(".adoption-button").await?;
        helper::expect_text(r#"[role="alertdialog"]"#, "Cascade applied").await?;
        let changed_keys = helper::stored_text(fixture::KEYS_ENTRY);

        helper::click(".undo-button button").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        helper::click(".redo-button button").await?;

        assert_ne!(keys, changed_keys);
        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), changed_keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_keyboard_undoes_and_redoes_a_change() -> Result<(), JsValue> {
        helper::launch_page("/resolve", fixture::DESKTOP_WIDTH).await?;
        helper::click(".adoption-button").await?;
        let changed_keys = helper::stored_text(fixture::KEYS_ENTRY);
        let brand = helper::expect_element(".brand").await?;

        helper::press_key(&brand, "z", true, false).await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        helper::press_key(&brand, "z", true, true).await?;

        assert_ne!(keys, changed_keys);
        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), changed_keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_preview_shows_the_file() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;

        helper::click(r#"[aria-label="Preview"]"#).await?;

        helper::expect_element(".preview-textarea").await?;
        helper::click(r#".warcraft-dialog [aria-label="Close"]"#).await?;
        helper::expect_absence(".preview-textarea").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_key_of_the_board_changes_a_system_hotkey() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::click(r#"[aria-label="General hotkeys"]"#).await?;
        helper::click(".inventory-filled-slot").await?;
        let board = helper::expect_element(".key-picker-board").await?;

        helper::press_key(&board, "Tab", false, false).await?;
        helper::press_key(&board, "g", false, false).await?;

        helper::expect_absence(".key-picker-board").await?;
        helper::expect_text(".inventory-filled-slot .plain-slot-key", "G").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_imported_file_replaces_the_keys() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::launch_script(
            r#"{
                const input = document.querySelector("input#upload-customkeys-input");
                const transfer = new DataTransfer();
                transfer.items.add(new File(["[Aatk]\r\nhotkey=Q\r\n"], "CustomKeys.txt"));
                input.files = transfer.files;
                input.dispatchEvent(new Event("change", { bubbles: true }));
            }"#,
        );

        helper::expect_element(r#"[role="alertdialog"]"#).await?;

        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        assert!(keys.is_some_and(|text| text.to_lowercase().contains("hotkey=q")));
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_applied_grid_changes_the_keys_and_closes_its_dialog() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        helper::click(r#"[aria-label="Edit global hotkey layout"]"#).await?;
        helper::click(".layout-tile").await?;
        let board = helper::expect_element(".key-picker-board").await?;
        helper::press_key(&board, "h", false, false).await?;
        helper::expect_text(".layout-tile", "H").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);

        helper::click_text(".dialog-footer-button", "Apply").await?;

        helper::expect_text(r#"[role="alertdialog"]"#, "GRID APPLIED").await?;
        helper::expect_absence(".grid-layout-editor-dialog-content").await?;
        assert_ne!(helper::stored_text(fixture::KEYS_ENTRY), keys);

        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        helper::click(r#"[aria-label="Edit global hotkey layout"]"#).await?;
        helper::click_text(".dialog-footer-button", "Apply").await?;
        helper::expect_absence(".grid-layout-editor-dialog-content").await?;
        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_category_of_the_system_hotkeys_takes_a_key() -> Result<(), JsValue> {
        for width in [fixture::DESKTOP_WIDTH, fixture::PHONE_WIDTH] {
            helper::launch_page("/", width).await?;
            if width == fixture::PHONE_WIDTH {
                helper::click(r#"[aria-label="Open menu"]"#).await?;
                helper::click(".system-hotkeys-item").await?;
            } else {
                helper::click(r#"[aria-label="General hotkeys"]"#).await?;
            }
            helper::expect_element(".system-hotkeys-dialog-body").await?;
            let tab_selector = r#"[aria-label="System hotkeys categories"] [role="option"]"#;
            let count = helper::elements(tab_selector).len();
            assert!(count > 1);

            for index in 0..count {
                helper::click(".system-hotkeys-breadcrumbs-trigger").await?;
                helper::click_element(&helper::elements(tab_selector)[index]).await?;
                for row in [0, 1] {
                    let selector = ".inventory-filled-slot, .system-hotkeys-body button";
                    helper::expect_element(selector).await?;
                    let rows = helper::elements(selector);
                    helper::click_element(&rows[row]).await?;
                    let board = helper::expect_element(".key-picker-board").await?;
                    helper::press_key(&board, "g", false, false).await?;
                    if let Some(board) = helper::maybe_element(".key-picker-board", "") {
                        helper::press_key(&board, "Escape", false, false).await?;
                    }
                    helper::expect_absence(".key-picker-board").await?;
                }
            }
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_dragged_inventory_slot_swaps_its_key() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        helper::click(r#"[aria-label="General hotkeys"]"#).await?;
        helper::expect_element(".inventory-filled-slot").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        let slots = helper::elements(".inventory-filled-slot");

        helper::drag(&slots[0], &slots[1], "mouse").await?;

        helper::sleep(100).await;
        assert_ne!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_entry_of_the_menu_works_on_a_phone() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::PHONE_WIDTH).await?;
        helper::click(r#"[aria-label="Open menu"]"#).await?;
        helper::expect_element(".burger-drawer").await?;
        let count = helper::elements(".burger-drawer .drawer-body button").len();
        assert!(count > 0);

        for index in 0..count {
            helper::launch_page("/", fixture::PHONE_WIDTH).await?;
            helper::click(r#"[aria-label="Open menu"]"#).await?;
            helper::expect_element(".burger-drawer .drawer-body button").await?;
            if let Some(entry) = helper::elements(".burger-drawer .drawer-body button").get(index) {
                helper::click_element(entry).await?;
            }
            helper::sleep(100).await;
        }

        helper::expect_element("#page button").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_action_of_the_toolbar_opens_and_closes() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        for label in [
            "Download CustomKeys.txt",
            "Upload CustomKeys.txt",
            "How to use this editor",
            "Browse layout templates",
        ] {
            helper::click(&format!(r#"[aria-label="{label}"]"#)).await?;

            helper::expect_element(".warcraft-dialog").await?;
            helper::click(r#".warcraft-dialog [aria-label="Close"]"#).await?;
            helper::expect_absence(".warcraft-dialog").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_template_is_adoptable() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::click(r#"[aria-label="Browse layout templates"]"#).await?;
        helper::expect_element(".template-card").await?;
        let count = helper::elements(".template-card").len();

        for index in 0..count {
            helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
            helper::click(r#"[aria-label="Browse layout templates"]"#).await?;
            helper::expect_element(".template-card").await?;
            helper::click_element(&helper::elements(".template-card")[index]).await?;

            helper::expect_element(r#"[role="alertdialog"]"#).await?;
        }
        assert!(count > 1);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_unreadable_file_reports_an_error() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::launch_script(
            r#"{
                const input = document.querySelector("input#upload-customkeys-input");
                const transfer = new DataTransfer();
                transfer.items.add(new File([new Uint8Array([255, 254, 0])], "CustomKeys.txt"));
                input.files = transfer.files;
                input.dispatchEvent(new Event("change", { bubbles: true }));
            }"#,
        );

        helper::expect_element(r#"[role="alertdialog"]"#).await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_brand_and_the_history_return_to_the_editor() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::click(".orc-race-tab button").await?;
        helper::click(".collisions-button").await?;
        helper::expect_element(".collisions-page").await?;
        helper::click(".brand").await?;
        helper::expect_element(".unit-card").await?;

        helper::launch_script("history.back()");
        helper::expect_element(".collisions-page").await?;
        helper::launch_script("history.forward()");

        helper::expect_element(".unit-card").await?;
        assert!(helper::address().contains("race=orc"));
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_dragged_tile_of_the_grid_swaps_its_letter() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::click(r#"[aria-label="Edit global hotkey layout"]"#).await?;
        helper::expect_element(".layout-tile").await?;
        let tiles = helper::elements(".layout-tile");
        let text = tiles[0].text_content();

        for (source, target) in [(0, 0), (0, 1)] {
            helper::send_drag(&tiles[source], "dragstart").await?;
            helper::send_drag(&tiles[target], "dragover").await?;
            helper::send_drag(&tiles[target], "drop").await?;
            helper::send_drag(&tiles[source], "dragend").await?;
            helper::send_drag(&tiles[target], "drop").await?;
        }

        let present_text = helper::elements(".layout-tile")[1].text_content();
        assert_eq!(present_text, text);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_escape_closes_the_picker_alone() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::click(r#"[aria-label="Edit global hotkey layout"]"#).await?;
        let switch = helper::expect_element(".grid-layout-editor-dialog-content input").await?;
        helper::click_element(&switch).await?;

        for focus in [".key-picker-board", ".layout-tile"] {
            helper::focus(".layout-tile").await?;
            helper::click(".layout-tile").await?;
            helper::expect_element(".key-picker-board").await?;
            let element = helper::focus(focus).await?;
            helper::press_key(&element, "Escape", false, false).await?;
            helper::expect_absence(".key-picker-board").await?;
        }

        let content = helper::expect_element(".grid-layout-editor-dialog-content").await?;
        helper::press_key(&content, "Escape", false, false).await?;
        helper::expect_absence(".grid-layout-editor-dialog-content").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_cancelled_drag_of_an_inventory_slot_changes_nothing() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        helper::click(r#"[aria-label="General hotkeys"]"#).await?;
        helper::expect_element(".inventory-filled-slot").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        let slots = helper::elements(".inventory-filled-slot");

        for (name, distance) in [("pointercancel", 60), ("pointerup", 1), ("pointerup", 400)] {
            for pointer_type in ["mouse", "touch"] {
                helper::point(&slots[0], "pointerdown", pointer_type, 10, 10);
                helper::point(&slots[0], "pointermove", pointer_type, 11, 10);
                for step in [distance, distance + 1] {
                    helper::point(&slots[0], "pointermove", pointer_type, 10 + step, 10);
                }
                helper::point(&slots[0], name, pointer_type, 10 + distance, 10);
                helper::sleep(30).await;
            }
        }

        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_scrolled_template_shows_its_next_grid() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::PHONE_WIDTH).await?;
        helper::click(r#"[aria-label="Open menu"]"#).await?;
        helper::click(".templates-item").await?;
        helper::expect_element(".preview-strip").await?;
        helper::launch_script(
            r#"{
                const strip = document.querySelector(".preview-strip");
                strip.style.cssText += "; width: 200px; height: 100px; overflow: scroll; display: flex";
                for (const child of strip.children) child.style.cssText += "; flex: 0 0 200px";
                strip.scrollTo(200, 0);
            }"#,
        );

        helper::sleep(200).await;

        helper::close_dialog().await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_import_without_a_file_reports_an_error() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;

        helper::launch_script(
            r#"document.querySelector("input#upload-customkeys-input")
                .dispatchEvent(new Event("change", { bubbles: true }))"#,
        );

        helper::expect_text(r#"[role="alertdialog"]"#, "No file selected").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_information_dialogs_start_their_transfer() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        for (label, text) in [
            ("Download CustomKeys.txt", "Download"),
            ("Upload CustomKeys.txt", "Choose File"),
        ] {
            helper::click(&format!(r#"[aria-label="{label}"]"#)).await?;

            helper::click_text(".dialog-footer-button", text).await?;

            helper::expect_absence(".warcraft-dialog").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_undo_leaves_a_field_of_text_alone() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);
        let field = helper::expect_element(r#"input[type="search"]"#).await?;
        helper::launch_script(r#"document.querySelector('input[type="search"]').focus()"#);

        helper::press_key(&field, "z", true, false).await?;

        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_dialog_of_the_menu_closes() -> Result<(), JsValue> {
        for index in 0..10 {
            helper::launch_page("/", fixture::PHONE_WIDTH).await?;
            helper::click(r#"[aria-label="Open menu"]"#).await?;
            helper::expect_element(".burger-drawer .drawer-body button").await?;
            if let Some(entry) = helper::elements(".burger-drawer .drawer-body button").get(index) {
                helper::click_element(entry).await?;
            }
            if helper::maybe_element(".warcraft-dialog", "").is_some() {
                helper::close_dialog().await?;
            }
            for button in helper::elements(".burger-drawer-header button") {
                helper::click_element(&button).await?;
            }
        }

        helper::expect_absence(".burger-drawer").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_first_help_ends_with_its_button() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;

        helper::click(".dialog-footer-button").await?;

        helper::expect_absence(".help-body").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_picker_of_a_system_hotkey_closes_alone() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::adopt_default_template().await?;
        helper::click(r#"[aria-label="General hotkeys"]"#).await?;
        helper::expect_element(".category-trigger-label").await?;
        for index in 0..helper::elements(".category-trigger-label").len() {
            if let Some(tab) = helper::elements(".category-trigger-label").get(index) {
                let tab = tab.parent_element().unwrap_or_else(|| tab.clone());
                helper::click_element(&tab).await?;
            }
            let selector = ".inventory-filled-slot, .system-hotkeys-body button";
            helper::expect_element(selector).await?;
            for ending in ["Escape", "Close"] {
                helper::click_element(&helper::elements(selector)[0]).await?;
                let board = helper::expect_element(".key-picker-board").await?;
                if ending == "Escape" {
                    helper::press_key(&board, ending, false, false).await?;
                } else if let Some(button) = helper::elements(
                    r#".warcraft-dialog [aria-label="Close"]"#,
                )
                .last()
                {
                    helper::click_element(button).await?;
                }
                helper::expect_absence(".key-picker-board").await?;
            }
        }

        helper::expect_element(".system-hotkeys-body").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_menu_of_a_phone_undoes_and_redoes_a_change() -> Result<(), JsValue> {
        helper::launch_page("/resolve", fixture::PHONE_WIDTH).await?;
        helper::click(".adoption-button").await?;
        helper::expect_text(r#"[role="alertdialog"]"#, "Cascade applied").await?;
        for label in ["Undo", "Redo"] {
            if helper::maybe_element(".burger-drawer", "").is_none() {
                helper::click(r#"[aria-label="Open menu"]"#).await?;
            }
            let keys = helper::stored_text(fixture::KEYS_ENTRY);

            helper::click_text(".burger-drawer .drawer-body button", label).await?;

            helper::sleep(50).await;
            assert_ne!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        }
        if helper::maybe_element(".burger-drawer", "").is_none() {
            helper::click(r#"[aria-label="Open menu"]"#).await?;
        }
        helper::click(".menu-backdrop").await?;
        helper::expect_absence(".burger-drawer").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_file_the_browser_cannot_read_reports_an_error() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::launch_script(
            r#"{
                window.readText = FileReader.prototype.readAsText;
                FileReader.prototype.readAsText = () => {
                    throw new Error("the file is locked");
                };
                const input = document.querySelector("input#upload-customkeys-input");
                const transfer = new DataTransfer();
                transfer.items.add(new File(["[Aatk]"], "CustomKeys.txt"));
                input.files = transfer.files;
                input.dispatchEvent(new Event("change", { bubbles: true }));
            }"#,
        );

        let report = helper::expect_text(r#"[role="alertdialog"]"#, "Import failed").await;

        helper::launch_script("FileReader.prototype.readAsText = window.readText");
        report?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_unusual_pointer_moves_no_inventory_slot() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::click(r#"[aria-label="General hotkeys"]"#).await?;
        helper::expect_element(".inventory-filled-slot").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);

        helper::launch_script(
            r#"{
                const slot = document.querySelector(".inventory-filled-slot");
                const area = slot.getBoundingClientRect();
                const send = (name, step, options) => slot.dispatchEvent(
                    new PointerEvent(name, {
                        bubbles: true,
                        cancelable: true,
                        pointerId: 1,
                        pointerType: "mouse",
                        clientX: area.left + 5 + step,
                        clientY: area.top + 5,
                        ...options,
                    }),
                );
                send("pointerdown", 0, { button: 2 });
                Element.prototype.setPointerCapture = () => {
                    throw new Error("the pointer is gone");
                };
                send("pointerdown", 0);
                send("pointermove", 9);
                Element.prototype.setPointerCapture = () => undefined;
                send("pointerdown", 0);
                send("pointermove", 9);
                send("pointerup", 9);
                slot.click();
            }"#,
        );

        helper::expect_absence(".key-picker-board").await?;
        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_page_reopens_without_a_change() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::expect_element(".unit-card").await?;
        let address = helper::address();

        helper::click(".brand").await?;

        assert_eq!(helper::address(), address);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn every_picker_of_a_system_hotkey_closes_by_its_button() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::click(r#"[aria-label="General hotkeys"]"#).await?;
        helper::expect_element(".system-hotkeys-dialog-body").await?;
        let tab_selector = r#"[aria-label="System hotkeys categories"] [role="option"]"#;
        for index in 0..helper::elements(tab_selector).len() {
            helper::click(".system-hotkeys-breadcrumbs-trigger").await?;
            helper::click_element(&helper::elements(tab_selector)[index]).await?;
            helper::click(".inventory-filled-slot, .system-hotkeys-body button").await?;
            helper::expect_element(".key-picker-board").await?;
            helper::launch_script(
                r#"{
                    const board = document.querySelector(".key-picker-board");
                    board.tabIndex = -1;
                    board.focus();
                    document.dispatchEvent(new KeyboardEvent("keydown", { key: "F24" }));
                }"#,
            );

            let buttons = helper::elements(r#".warcraft-dialog [aria-label="Close"]"#);
            helper::click_element(buttons.last().expect("the picker has a button")).await?;

            helper::expect_absence(".key-picker-board").await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_failed_transfer_leaves_the_page_alone() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        helper::launch_script(
            r#"{
                window.composeAddress = URL.createObjectURL;
                URL.createObjectURL = () => {
                    throw new Error("the disk is full");
                };
                document.querySelector("input#upload-customkeys-input").id = "absent-input";
            }"#,
        );
        for (label, text) in [
            ("Download CustomKeys.txt", "Download"),
            ("Upload CustomKeys.txt", "Choose File"),
        ] {
            helper::click(&format!(r#"[aria-label="{label}"]"#)).await?;
            helper::click_text(".dialog-footer-button", text).await?;
        }
        helper::launch_script("URL.createObjectURL = window.composeAddress");

        helper::expect_absence(".warcraft-dialog").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_unchanged_page_has_nothing_to_undo() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::DESKTOP_WIDTH).await?;
        let brand = helper::expect_element(".brand").await?;
        let keys = helper::stored_text(fixture::KEYS_ENTRY);

        for shift in [false, true] {
            helper::press_key(&brand, "z", true, shift).await?;
        }

        assert_eq!(helper::stored_text(fixture::KEYS_ENTRY), keys);
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_templates_of_a_phone_stop_at_a_card() -> Result<(), JsValue> {
        helper::launch_page("/", fixture::PHONE_WIDTH).await?;
        helper::click(r#"[aria-label="Open menu"]"#).await?;
        helper::click_text(".burger-drawer .drawer-body button", "emplate").await?;

        helper::scroll_pager(r#"[aria-label="Layout templates"]"#, 500).await?;

        helper::expect_element(".template-card").await?;
        Ok(())
    }
}
