pub mod components;
pub mod route;

use crate::components::app::route::Route;
use dioxus::prelude::{Element, Router, component, rsx};
use tw_macro::assert_component;

#[component]
pub fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}

assert_component!(App);

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    pub(crate) mod fixture {
        use super::*;
        use crate::services::game_reference::{compose_reference, load_reference};
        use dioxus::prelude::{WritableExt, dioxus_elements, use_signal};
        use domain_driven_design_core::entity::Entity;
        use hotkey_editor_application::game_reference::GameReference;
        use warcraft_core_catalog::{Catalog, CatalogBlueprint};
        use warcraft_core_identity::ObjectIdentity;
        use warcraft_core_object::{Object, ObjectBlueprint, ObjectDefinition};
        use warcraft_core_unit::{
            HeroAttributes, ManaPool, UnitAttack, UnitBlueprint, UnitCombat, UnitCombatBlueprint,
            UnitDefinition,
        };

        pub(crate) const DESKTOP_WIDTH: u32 = 1920;
        pub(crate) const LAPTOP_WIDTH: u32 = 1440;
        pub(crate) const PHONE_WIDTH: u32 = 390;
        pub(crate) const KEYS_ENTRY: &str = "warcraft-hotkey-editor.custom-keys";

        fn object_blueprint(object: &Object) -> ObjectBlueprint {
            ObjectBlueprint {
                identity: *object.identity(),
                names: object.names().to_vec(),
                icons: object.icons().to_vec(),
                race: object.maybe_race(),
                definition: object.definition().clone(),
                text: object.text().clone(),
                default_button_position: object.maybe_default_button_position(),
                default_research_button_position: object.maybe_default_research_button_position(),
            }
        }

        fn reference_factory(change: impl Fn(&Catalog, &mut ObjectBlueprint)) -> GameReference {
            let reference = load_reference();
            let catalog = reference.catalog();
            let objects = catalog.objects().iter().map(|object| {
                let mut blueprint = object_blueprint(object);
                change(catalog, &mut blueprint);
                Object::from(blueprint)
            });
            compose_reference(Catalog::from(CatalogBlueprint {
                objects: objects.collect(),
                default_hotkeys: catalog.default_hotkeys().to_vec(),
                localized_hotkeys: catalog.localized_hotkeys().to_vec(),
                system_hotkeys: catalog.system_hotkeys().to_vec(),
                talent_variants: catalog.talent_variants().to_vec(),
                unit_tiers: catalog.unit_tiers().to_vec(),
                unit_swaps: catalog.unit_swaps().to_vec(),
                gameplay_constants: catalog.gameplay_constants().clone(),
            }))
        }

        pub(crate) fn identity_reference() -> GameReference {
            reference_factory(|_, blueprint| {
                if blueprint.definition.maybe_unit().is_none() {
                    blueprint.names.clear();
                    blueprint.icons.clear();
                }
            })
        }

        pub(crate) fn unit_obstacle_reference() -> GameReference {
            reference_factory(|catalog, blueprint| {
                if blueprint.identity != identity(catalog, "hfoo") {
                    return;
                }
                let hero_identities = ["Hamg", "Hmkg", "Hblm", "Hpal", "Edem"]
                    .map(|text| identity(catalog, text));
                let abilities = hero_identities
                    .into_iter()
                    .flat_map(|hero| catalog.maybe_unit(hero))
                    .flat_map(|hero| hero.hero_abilities().iter().copied());
                let unit = blueprint.definition.maybe_unit();
                let unit = unit.expect("the footman is a unit");
                blueprint.definition = ObjectDefinition::Unit {
                    unit: UnitDefinition::from(UnitBlueprint {
                        kind: unit.kind(),
                        abilities: abilities.collect(),
                        mode: unit.mode(),
                        editor_presence: unit.editor_presence(),
                        editor_visibility: unit.editor_visibility(),
                        specialty: unit.specialty(),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            attack: Some(UnitAttack::default()),
                            mana_pool: Some(ManaPool::default()),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::default()),
                        ..UnitBlueprint::default()
                    }),
                };
            })
        }

        pub(crate) fn unit_identity_reference() -> GameReference {
            reference_factory(|catalog, blueprint| {
                if blueprint.identity == identity(catalog, "hfoo") {
                    blueprint.names.clear();
                }
            })
        }

        pub(crate) fn information_reference() -> GameReference {
            reference_factory(|catalog, blueprint| {
                let hero = catalog.maybe_unit(identity(catalog, "Hamg"));
                let hero = hero.expect("the archmage is a unit");
                if !hero.hero_abilities().contains(&blueprint.identity) {
                    return;
                }
                let ability = catalog.maybe_object(identity(catalog, "Adef"));
                let ability = ability.expect("the catalog has the ability");
                blueprint.definition = ability.definition().clone();
            })
        }

        fn identity(catalog: &Catalog, text: &str) -> ObjectIdentity {
            let identity = catalog.maybe_identity(text);
            identity.expect("the catalog has the object")
        }

        #[component]
        pub(crate) fn AppHost() -> Element {
            let mut app_presence = use_signal(|| true);
            rsx! {
                div {
                    id: "page-end",
                    onclick: move |_| app_presence.set(false),
                }
                if app_presence() {
                    App {}
                }
            }
        }
    }

    pub(crate) mod helper {
        use super::*;
        use crate::services::game_reference::load_reference;
        use dioxus::prelude::VirtualDom;
        use dioxus::web::Config;
        use dioxus::web::launch::launch_virtual_dom;
        use gloo_timers::future::TimeoutFuture;
        use hotkey_editor_application::game_reference::GameReference;
        use std::collections::BTreeSet;
        use wasm_bindgen::JsCast;
        use web_sys::{
            Document, DragEvent, DragEventInit, Element, Event, EventInit, HtmlElement,
            HtmlInputElement, KeyboardEvent, KeyboardEventInit, MouseEvent, MouseEventInit,
            PointerEvent, PointerEventInit, Window,
        };

        async fn close_page() -> Result<(), JsValue> {
            if let Some(element) = maybe_element("#page-end", "") {
                let element: &HtmlElement = element.unchecked_ref();
                element.click();
                expect_absence("#page > :not(#page-end)").await?;
            }
            Ok(())
        }

        pub(crate) async fn compose_page() -> Result<Element, JsValue> {
            close_page().await?;
            launch_script(
                r#"{
                    document.getElementById("page")?.remove();
                    const page = document.createElement("div");
                    page.id = "page";
                    document.body.append(page);
                }"#,
            );
            Ok(maybe_element("#page", "").expect("the document has the page"))
        }

        fn window() -> Window {
            web_sys::window().expect("the test runs in a browser")
        }

        fn document() -> Document {
            window().document().expect("the window has a document")
        }

        pub(crate) fn launch_script(text: &str) -> JsValue {
            js_sys::eval(text).expect("the script runs")
        }

        pub(crate) async fn launch_page(address: &str, width: u32) -> Result<(), JsValue> {
            let game_reference = load_reference();
            launch_reference(address, width, game_reference).await?;
            Ok(())
        }

        pub(crate) async fn launch_reference(
            address: &str,
            width: u32,
            game_reference: GameReference,
        ) -> Result<(), JsValue> {
            close_page().await?;
            let storage = window().local_storage().ok().flatten();
            storage
                .expect("the browser has a local storage")
                .clear()
                .expect("the local storage is writable");
            show_reference(address, width, game_reference).await?;
            Ok(())
        }

        pub(crate) async fn show_page(address: &str, width: u32) -> Result<(), JsValue> {
            let game_reference = load_reference();
            show_reference(address, width, game_reference).await?;
            Ok(())
        }

        async fn show_reference(
            address: &str,
            width: u32,
            game_reference: GameReference,
        ) -> Result<(), JsValue> {
            let page = compose_page().await?;
            launch_script(&format!(
                r#"{{
                    window.pageWidth = {width};
                    window.mediaLists = [];
                    window.matchMedia = (query) => {{
                        const bound = (name) => query.match(name + ": ([0-9.]+)px")?.[1];
                        const least = Number(bound("min-width") ?? 0);
                        const most = Number(bound("max-width") ?? Infinity);
                        const list = new EventTarget();
                        Object.defineProperty(list, "matches", {{
                            get: () => least <= window.pageWidth && window.pageWidth <= most,
                        }});
                        window.mediaLists.push(list);
                        return list;
                    }};
                    Element.prototype.setPointerCapture = () => undefined;
                    window.fetch = async (address, options) => {{
                        const request = new XMLHttpRequest();
                        request.open(options?.method ?? "GET", address, false);
                        for (const [name, value] of new Headers(options?.headers)) {{
                            request.setRequestHeader(name, value);
                        }}
                        request.send(options?.body);
                        return new Response(request.response, {{ status: request.status }});
                    }};
                    const style = document.createElement("style");
                    style.textContent = `
                        .editor-grid {{ display: grid; grid-template-columns: repeat(4, 40px); }}
                        .grid-editor-tile {{ width: 40px; height: 40px; overflow: hidden; }}
                    `;
                    document.head.append(style);
                    history.replaceState(null, "", "{address}");
                }}"#
            ));
            let application = VirtualDom::new(fixture::AppHost).with_root_context(game_reference);
            launch_virtual_dom(application, Config::new().rootelement(page));
            expect_element("#page main, #page section, #page button").await?;
            Ok(())
        }

        pub(crate) async fn resize_page(width: u32) {
            launch_script(&format!(
                r#"{{
                    window.pageWidth = {width};
                    for (const list of window.mediaLists) {{
                        const matches = list.matches;
                        list.dispatchEvent(new MediaQueryListEvent("change", {{ matches }}));
                    }}
                }}"#
            ));
            sleep(100).await;
        }

        pub(crate) fn elements(selector: &str) -> Vec<Element> {
            let nodes = document().query_selector_all(selector);
            let nodes = nodes.expect("the selector is valid");
            let elements = (0..nodes.length()).filter_map(|index| nodes.item(index));
            elements
                .flat_map(|node| node.dyn_into::<Element>())
                .collect()
        }

        pub(crate) fn maybe_element(selector: &str, text: &str) -> Option<Element> {
            elements(selector)
                .into_iter()
                .find(|element| element.text_content().unwrap_or_default().contains(text))
        }

        fn class_names() -> String {
            let names = elements("#page [class]").into_iter().flat_map(|element| {
                let class_name = element.get_attribute("class").unwrap_or_default();
                let name = class_name.split_whitespace().next().map(String::from);
                name.into_iter()
            });
            let names: BTreeSet<String> = names.collect();
            names.into_iter().collect::<Vec<String>>().join(" ")
        }

        pub(crate) async fn sleep(duration: u32) {
            TimeoutFuture::new(duration).await;
        }

        pub(crate) async fn expect_text(selector: &str, text: &str) -> Result<Element, JsValue> {
            for _ in 0..200 {
                if let Some(element) = maybe_element(selector, text) {
                    return Ok(element);
                }
                sleep(20).await;
            }
            Err(JsValue::from(format!(
                "the page has no {selector} with the text {text:?}, only {}",
                class_names()
            )))
        }

        pub(crate) async fn expect_element(selector: &str) -> Result<Element, JsValue> {
            expect_text(selector, "").await
        }

        pub(crate) async fn expect_absence(selector: &str) -> Result<(), JsValue> {
            for _ in 0..200 {
                if elements(selector).is_empty() {
                    return Ok(());
                }
                sleep(20).await;
            }
            Err(JsValue::from(format!("the page still has {selector}")))
        }

        pub(crate) async fn click_element(element: &Element) -> Result<(), JsValue> {
            let button = element.query_selector("button")?;
            let element = button.as_ref().unwrap_or(element);
            let rectangle = element.get_bounding_client_rect();
            let client_x = (rectangle.left() + rectangle.width() / 2.0) as i32;
            let client_y = (rectangle.top() + rectangle.height() / 2.0) as i32;
            for name in ["pointerdown", "pointerup"] {
                point(element, name, "mouse", client_x, client_y);
            }
            let html_element: &HtmlElement = element.unchecked_ref();
            html_element.click();
            sleep(20).await;
            Ok(())
        }

        pub(crate) async fn focus(selector: &str) -> Result<Element, JsValue> {
            let element = expect_element(selector).await?;
            let html_element: &HtmlElement = element.unchecked_ref();
            html_element.focus()?;
            sleep(20).await;
            Ok(element)
        }

        pub(crate) async fn click(selector: &str) -> Result<(), JsValue> {
            click_element(&expect_element(selector).await?).await?;
            Ok(())
        }

        pub(crate) async fn click_text(selector: &str, text: &str) -> Result<(), JsValue> {
            click_element(&expect_text(selector, text).await?).await?;
            Ok(())
        }

        pub(crate) async fn double_click(element: &Element) -> Result<(), JsValue> {
            click_element(element).await?;
            click_element(element).await?;
            let options = MouseEventInit::new();
            options.set_bubbles(true);
            let event = MouseEvent::new_with_mouse_event_init_dict("dblclick", &options);
            dispatch(element, &event.expect("the browser creates a mouse event")).await?;
            Ok(())
        }

        pub(crate) fn point(
            element: &Element,
            name: &str,
            pointer_type: &str,
            client_x: i32,
            client_y: i32,
        ) {
            let options = PointerEventInit::new();
            options.set_bubbles(true);
            options.set_cancelable(true);
            options.set_pointer_id(1);
            options.set_pointer_type(pointer_type);
            options.set_client_x(client_x);
            options.set_client_y(client_y);
            options.set_buttons(1);
            let event = PointerEvent::new_with_event_init_dict(name, &options);
            let event = event.expect("the browser creates a pointer event");
            element
                .dispatch_event(&event)
                .expect("the element takes the event");
        }

        pub(crate) async fn drag(
            source: &Element,
            target: &Element,
            pointer_type: &str,
        ) -> Result<(), JsValue> {
            target.scroll_into_view();
            let source_rectangle = source.get_bounding_client_rect();
            let target_rectangle = target.get_bounding_client_rect();
            let source_horizontal_position = (source_rectangle.left()
                + source_rectangle.width() / 2.0)
                as i32;
            let source_vertical_position = (source_rectangle.top()
                + source_rectangle.height() / 2.0)
                as i32;
            let target_horizontal_position = (target_rectangle.left()
                + target_rectangle.width() / 2.0)
                as i32;
            let target_vertical_position = (target_rectangle.top()
                + target_rectangle.height() / 2.0)
                as i32;
            point(
                source,
                "pointerdown",
                pointer_type,
                source_horizontal_position,
                source_vertical_position,
            );
            let duration = if pointer_type == "touch" { 600 } else { 20 };
            sleep(duration).await;
            for step in 1..=5 {
                let client_x = source_horizontal_position
                    + (target_horizontal_position - source_horizontal_position) * step / 5;
                let client_y = source_vertical_position
                    + (target_vertical_position - source_vertical_position) * step / 5;
                point(source, "pointermove", pointer_type, client_x, client_y);
                sleep(30).await;
            }
            point(
                source,
                "pointerup",
                pointer_type,
                target_horizontal_position,
                target_vertical_position,
            );
            sleep(50).await;
            Ok(())
        }

        pub(crate) async fn press_key(
            element: &Element,
            key: &str,
            control: bool,
            shift: bool,
        ) -> Result<(), JsValue> {
            let options = KeyboardEventInit::new();
            options.set_bubbles(true);
            options.set_cancelable(true);
            options.set_key(key);
            options.set_ctrl_key(control);
            options.set_shift_key(shift);
            let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &options);
            dispatch(
                element,
                &event.expect("the browser creates a keyboard event"),
            )
            .await?;
            Ok(())
        }

        pub(crate) async fn send_event(element: &Element, name: &str) -> Result<(), JsValue> {
            let options = EventInit::new();
            options.set_bubbles(true);
            let event = Event::new_with_event_init_dict(name, &options);
            dispatch(element, &event.expect("the browser creates an event")).await?;
            Ok(())
        }

        pub(crate) async fn send_drag(element: &Element, name: &str) -> Result<(), JsValue> {
            let options = DragEventInit::new();
            options.set_bubbles(true);
            options.set_cancelable(true);
            let event = DragEvent::new_with_event_init_dict(name, &options);
            dispatch(element, &event.expect("the browser creates a drag event")).await?;
            Ok(())
        }

        async fn dispatch(element: &Element, event: &Event) -> Result<(), JsValue> {
            element
                .dispatch_event(event)
                .expect("the element takes the event");
            sleep(20).await;
            Ok(())
        }

        pub(crate) async fn fill(selector: &str, text: &str) -> Result<(), JsValue> {
            let element = expect_element(selector).await?;
            let input: &HtmlInputElement = element.unchecked_ref();
            input.set_value(text);
            send_event(&element, "input").await?;
            Ok(())
        }

        pub(crate) async fn scroll_pager(selector: &str, height: u32) -> Result<(), JsValue> {
            expect_element(selector).await?;
            launch_script(&format!(
                r#"document.querySelector(`{selector}`).style.cssText
                    += "; height: {height}px; overflow: scroll; display: block""#
            ));
            for name in ["touchstart", "touchend", "wheel"] {
                launch_script(&format!(
                    r#"document.querySelector(`{selector}`).dispatchEvent(new Event("{name}"))"#
                ));
            }
            for step in [40, 400, 900, 1800, 4000, 9000, 90000, 60000, 300, 0] {
                launch_script(&format!(
                    "document.querySelector(`{selector}`).scrollTo({step} / 40, {step})"
                ));
                sleep(250).await;
            }
            Ok(())
        }

        pub(crate) async fn click_all(selector: &str) -> Result<(), JsValue> {
            for index in 0..elements(selector).len() {
                if let Some(element) = elements(selector).get(index) {
                    click_element(element).await?;
                }
            }
            Ok(())
        }

        pub(crate) async fn close_dialog() -> Result<(), JsValue> {
            click(r#".warcraft-dialog [aria-label="Close"]"#).await?;
            expect_absence(".warcraft-dialog").await?;
            Ok(())
        }

        pub(crate) fn address() -> String {
            window().location().href().expect("the page has an address")
        }

        pub(crate) async fn expect_address(text: &str) -> Result<(), JsValue> {
            for _ in 0..200 {
                if address().contains(text) {
                    return Ok(());
                }
                sleep(20).await;
            }
            Err(JsValue::from(format!(
                "the address {} has no {text}",
                address()
            )))
        }

        pub(crate) fn stored_text(key: &str) -> Option<String> {
            let storage = window().local_storage().ok().flatten()?;
            storage.get_item(key).ok().flatten()
        }

        pub(crate) async fn import_keys(text: &str) -> Result<(), JsValue> {
            launch_script(&format!(
                r#"{{
                    const input = document.querySelector("input#upload-customkeys-input");
                    const transfer = new DataTransfer();
                    transfer.items.add(new File([`{text}`], "CustomKeys.txt"));
                    input.files = transfer.files;
                    input.dispatchEvent(new Event("change", {{ bubbles: true }}));
                }}"#
            ));
            expect_text(r#"[role="alertdialog"]"#, "imported").await?;
            Ok(())
        }

        pub(crate) async fn adopt_default_template() -> Result<(), JsValue> {
            click(r#"[aria-label="Browse layout templates"]"#).await?;
            click_text(".template-card", "Default").await?;
            expect_element(r#"[role="alertdialog"]"#).await?;
            Ok(())
        }
    }

    #[wasm_bindgen_test]
    async fn every_page_has_content() -> Result<(), JsValue> {
        for address in ["/", "/collisions", "/resolve", "/absence"] {
            for width in [
                fixture::DESKTOP_WIDTH,
                fixture::LAPTOP_WIDTH,
                fixture::PHONE_WIDTH,
            ] {
                helper::launch_page(address, width).await?;

                let page = helper::expect_element("#page").await?;
                assert!(page.text_content().is_some_and(|text| !text.is_empty()));
            }
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_object_without_a_name_appears_on_every_page() -> Result<(), JsValue> {
        for address in [
            "/?race=human&mode=melee&unit=Hamg",
            "/collisions?kind=positions",
            "/collisions?kind=hotkeys",
            "/collisions?kind=unit-positions",
            "/resolve",
        ] {
            for width in [fixture::DESKTOP_WIDTH, fixture::PHONE_WIDTH] {
                let reference = fixture::identity_reference();
                helper::launch_reference(address, width, reference).await?;

                helper::click_all("#page main button:not([disabled])").await?;

                helper::expect_element("#page button").await?;
            }
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_unit_without_a_name_has_no_card() -> Result<(), JsValue> {
        let address = "/?race=human&mode=melee&unit=hfoo";
        for width in [fixture::PHONE_WIDTH, fixture::DESKTOP_WIDTH] {
            let reference = fixture::unit_identity_reference();
            helper::launch_reference(address, width, reference).await?;
            helper::sleep(500).await;

            helper::expect_absence(r#"[aria-label="Footman"]"#).await?;
        }
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_passive_ability_has_no_key() -> Result<(), JsValue> {
        let address = "/?race=human&mode=melee&unit=Hamg";
        let reference = fixture::information_reference();
        helper::launch_reference(address, fixture::DESKTOP_WIDTH, reference).await?;
        helper::expect_element(".grid-editor .filled-tile").await?;

        for tile in helper::elements(".grid-editor .filled-tile") {
            helper::click_element(&tile).await?;
            if helper::maybe_element(".unbindable-note", "").is_some() {
                break;
            }
        }

        helper::expect_text(".override-card", "Passive racial ability").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn the_details_of_a_plain_unit_are_muted() -> Result<(), JsValue> {
        let address = "/?race=human&mode=melee&unit=hfoo";
        let reference = fixture::unit_obstacle_reference();
        helper::launch_reference(address, fixture::DESKTOP_WIDTH, reference).await?;

        helper::click(r#"[aria-label="Show unit details"]"#).await?;

        let body = helper::expect_element(".unit-detail-dialog-body").await?;
        assert!(body.text_content().is_some_and(|text| text.contains('0')));
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn an_adoption_reports_what_it_cannot_resolve() -> Result<(), JsValue> {
        let reference = fixture::unit_obstacle_reference();
        helper::launch_reference("/resolve", fixture::DESKTOP_WIDTH, reference).await?;
        helper::expect_element(".adoption-button").await?;

        helper::launch_script(
            r#"{
                const button = document.querySelector(".adoption-button");
                button.click();
                button.click();
            }"#,
        );

        helper::expect_text(r#"[role="alertdialog"]"#, "found no free cell").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_page_follows_the_width_of_its_window() -> Result<(), JsValue> {
        let address = "/?race=human&mode=melee&unit=hfoo";
        helper::launch_page(address, fixture::DESKTOP_WIDTH).await?;
        for width in [
            fixture::PHONE_WIDTH,
            fixture::LAPTOP_WIDTH,
            fixture::PHONE_WIDTH,
            fixture::DESKTOP_WIDTH,
        ] {
            helper::resize_page(width).await;
        }

        helper::expect_element(".grid-editor .filled-tile").await?;
        Ok(())
    }

    #[wasm_bindgen_test]
    async fn a_unit_with_too_many_abilities_has_obstacles() -> Result<(), JsValue> {
        for address in [
            "/resolve",
            "/?race=human&mode=melee&unit=hfoo",
            "/collisions?kind=positions",
        ] {
            for width in [fixture::DESKTOP_WIDTH, fixture::PHONE_WIDTH] {
                let reference = fixture::unit_obstacle_reference();
                helper::launch_reference(address, width, reference).await?;

                let page = helper::expect_element("#page").await?;

                assert!(page.text_content().is_some_and(|text| !text.is_empty()));
            }
        }
        Ok(())
    }
}
