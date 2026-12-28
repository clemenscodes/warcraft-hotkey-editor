use crate::components::app::components::shell::Shell;
use crate::components::app::components::shell::components::collisions_page::CollisionsPage;
use crate::components::app::components::shell::components::editor_page::EditorPage;
use crate::components::app::components::shell::components::resolve_page::ResolvePage;
use dioxus::prelude::{Routable, VNode, dioxus_router, rsx};

#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[layout(Shell)]
    #[redirect("/:..segments", |segments: Vec<String>| {
        let _ = segments;
        Self::default()
    })]
    #[route("/?:race&:mode&:unit&:search_query", EditorPage)]
    Editor {
        race: Option<String>,
        mode: Option<String>,
        unit: Option<String>,
        search_query: Option<String>,
    },
    #[route("/collisions?:kind&:entry", CollisionsPage)]
    Collisions {
        kind: Option<String>,
        entry: Option<String>,
    },
    #[route("/resolve?:entry", ResolvePage)]
    Resolve { entry: Option<String> },
}

impl Default for Route {
    fn default() -> Self {
        Self::Editor {
            race: None,
            mode: None,
            unit: None,
            search_query: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;
    use wasm_bindgen_test::wasm_bindgen_test;

    mod fixture {
        use std::fmt;

        pub(super) struct Page {
            pub(super) line_count: usize,
        }

        impl fmt::Write for Page {
            fn write_str(&mut self, _text: &str) -> fmt::Result {
                let line_count = self.line_count.checked_sub(1);
                self.line_count = line_count.ok_or(fmt::Error)?;
                Ok(())
            }
        }
    }

    #[wasm_bindgen_test]
    fn an_address_names_its_route() {
        let addresses = ["/collisions?kind=positions&entry=", "/resolve?entry="];

        let routes = addresses.map(|address| address.parse::<Route>());

        let texts = routes.map(|route| route.map(|route| route.to_string()).ok());
        assert_eq!(texts, addresses.map(|address| Some(address.to_owned())));
    }

    #[wasm_bindgen_test]
    fn a_route_has_no_page_below_its_own() {
        let route = Route::default();

        let content = route.render(9);

        assert_eq!(content.ok(), VNode::empty().ok());
    }

    #[wasm_bindgen_test]
    fn a_page_without_a_line_ends_the_address() {
        let addresses = [
            "/?race=human&mode=melee&unit=hfoo&search_query=footman",
            "/collisions?kind=positions&entry=hfoo",
            "/resolve?entry=hfoo",
        ];

        for address in addresses {
            let route = address.parse::<Route>().expect("the address has a route");
            let outcomes = (0..64)
                .map(|line_count| write!(fixture::Page { line_count }, "{route}"));
            let outcomes = outcomes.collect::<Vec<_>>();
            assert!(outcomes.iter().any(Result::is_err));
            assert!(outcomes.iter().any(Result::is_ok));
        }
    }
}
