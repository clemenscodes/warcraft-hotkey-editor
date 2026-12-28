use super::model::StrengthRowModel;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use warcraft_core_statistics::AttributeStatistic;
use warcraft_core_statistics::Gain;
use warcraft_core_unit::PrimaryAttribute;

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
