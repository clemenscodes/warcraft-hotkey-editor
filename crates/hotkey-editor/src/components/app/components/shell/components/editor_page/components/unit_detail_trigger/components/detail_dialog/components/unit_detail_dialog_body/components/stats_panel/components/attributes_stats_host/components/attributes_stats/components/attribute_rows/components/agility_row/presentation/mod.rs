use super::model::AgilityRowModel;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use warcraft_core_statistics::AttributeStatistic;
use warcraft_core_statistics::Gain;
use warcraft_core_unit::PrimaryAttribute;

pub(super) struct AgilityRowPresentation {
    pub(super) statistic: AttributeStatistic,
    pub(super) growth: Gain,
    pub(super) label: String,
}

pub(super) fn use_agility_row(props: &AgilityRowModel) -> AgilityRowPresentation {
    let statistic = props.statistic;
    let growth = statistic.growth();
    let attribute = PrimaryAttribute::Agility;
    let label = attribute.to_string();
    AgilityRowPresentation {
        statistic,
        growth,
        label,
    }
}

impl Layer for AgilityRowPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for AgilityRowPresentation {
    type Model = AgilityRowModel;
}
