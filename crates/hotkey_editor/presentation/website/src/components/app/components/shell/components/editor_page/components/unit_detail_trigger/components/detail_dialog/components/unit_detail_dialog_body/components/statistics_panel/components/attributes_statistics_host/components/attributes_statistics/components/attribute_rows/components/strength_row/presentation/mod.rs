use super::model::StrengthRowModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::statistics::Gain;
use hotkey_editor_application::statistics::hero::AttributeStatistic;
use hotkey_editor_application::statistics::hero::PrimaryAttribute;

pub(super) struct StrengthRowPresentation {
    pub(super) statistic: AttributeStatistic,
    pub(super) growth: Gain,
    pub(super) label: String,
}

pub(super) fn use_strength_row(props: &StrengthRowModel) -> StrengthRowPresentation {
    let statistic = props.statistic;
    let growth = statistic.growth();
    let attribute = PrimaryAttribute::Strength;
    let label = attribute.to_string();
    StrengthRowPresentation {
        statistic,
        growth,
        label,
    }
}

impl Layer for StrengthRowPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for StrengthRowPresentation {
    type Model = StrengthRowModel;
}
