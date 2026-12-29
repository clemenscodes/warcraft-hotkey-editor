use crate::services::carriers::CarrierUnitView;
use crate::services::navigation::view_navigation::ViewNavigationContext;
use dioxus::prelude::{EventHandler, MouseEvent};
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) struct CarrierCardInputs {
    pub(super) carrier: CarrierUnitView,
    pub(super) view_navigation: ViewNavigationContext,
}

pub(super) struct CarrierCardPresentation {
    pub(super) icon_source: Option<String>,
    pub(super) icon_alternative: String,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) name: String,
    pub(super) unit_identity: ObjectIdentity,
}

impl From<CarrierCardInputs> for CarrierCardPresentation {
    fn from(inputs: CarrierCardInputs) -> Self {
        let carrier = inputs.carrier;
        let view_navigation = inputs.view_navigation;
        let unit_identity = carrier.unit_identity();
        let name = carrier.name().to_owned();
        let icon_source = carrier.icon_address().map(str::to_owned);
        let icon_alternative = name.clone();
        let click_handler = EventHandler::new(move |_event: MouseEvent| {
            view_navigation.open_unit(unit_identity)
        });
        Self {
            icon_source,
            icon_alternative,
            click_handler,
            name,
            unit_identity,
        }
    }
}
use super::model::CarrierCardModel;
use crate::services::navigation::context::use_view_navigation;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) fn use_carrier_card(props: &CarrierCardModel) -> CarrierCardPresentation {
    let view_navigation = use_view_navigation();
    let carrier = props.carrier.clone();
    let inputs = CarrierCardInputs {
        carrier,
        view_navigation,
    };
    CarrierCardPresentation::from(inputs)
}

impl Layer for CarrierCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for CarrierCardPresentation {
    type Model = CarrierCardModel;
}
