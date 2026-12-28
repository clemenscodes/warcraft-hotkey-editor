mod model;
mod view;

pub use view::CoordinateView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CoordinateModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn Coordinate(props: CoordinateView) -> Element {
    let model = CoordinateModel::from(&props);
    let coordinate = model.coordinate;
    let column = u8::from(coordinate.column());
    let row = u8::from(coordinate.row());
    rsx! {
        span {
            class: CLASS,
            "Column {column} Row {row}"
        }
    }
}

assert_component!(Coordinate);
