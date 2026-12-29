pub mod persistence;

use crate::grid_layout::persistence::GridLayoutPersistence;
use dioxus::prelude::{Signal, WritableExt};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hotkey_editor_application::grid::layout::{GridLayout, LayoutRepository};
use std::convert::Infallible;

#[derive(Clone, Copy)]
pub struct GridLayoutRepository {
    layout: Signal<GridLayout>,
}

impl From<Signal<GridLayout>> for GridLayoutRepository {
    fn from(layout: Signal<GridLayout>) -> Self {
        Self { layout }
    }
}

impl Layer for GridLayoutRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for GridLayoutRepository {}

impl Port for GridLayoutRepository {}

impl DrivenPort for GridLayoutRepository {}

impl LayoutRepository for GridLayoutRepository {
    type RepositoryError = Infallible;

    fn try_save_layout(&self, grid_layout: GridLayout) -> Result<(), Infallible> {
        GridLayoutPersistence::save(grid_layout);
        let mut layout_signal = self.layout;
        layout_signal.set(grid_layout);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use dioxus::prelude::ReadableExt;
    use dioxus::prelude::{ScopeId, VNode, VirtualDom};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    fn application_factory() -> VirtualDom {
        VirtualDom::new(VNode::empty)
    }

    #[wasm_bindgen_test]
    fn a_saved_layout_reaches_the_signal_and_the_storage() {
        application_factory().in_scope(ScopeId::ROOT, || {
            let grid_layout = "WQERASDFZXCV".parse().expect("the text is a layout");
            let layout = Signal::new(GridLayout::default());
            let repository = GridLayoutRepository::from(layout);

            let outcome = repository.try_save_layout(grid_layout);

            assert_eq!(outcome, Ok(()));
            assert_eq!(*layout.peek(), grid_layout);
            assert_eq!(GridLayoutPersistence::load(), Some(grid_layout));
        });
    }
}
