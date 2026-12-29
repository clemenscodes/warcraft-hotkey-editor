use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use warcraft_application::catalog::Catalog;
use warcraft_application::matchup::Matchups;
use warcraft_application::unit::Units;

#[derive(Clone)]
pub struct GameModel {
    pub(crate) catalog: Catalog,
    pub(crate) units: Units,
    pub(crate) matchups: Matchups,
}

impl Layer for GameModel {
    type Layer = InfrastructureLayer;
}

impl Adapter for GameModel {}

impl AntiCorruptionLayer for GameModel {}

impl Port for GameModel {}

impl DrivenPort for GameModel {}

impl From<Catalog> for GameModel {
    fn from(catalog: Catalog) -> Self {
        let units = Units::from(catalog.clone());
        let matchups = Matchups::from(catalog.clone());
        Self {
            catalog,
            units,
            matchups,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use super::*;
        use warcraft_application::catalog::source::CatalogSource as _;
        use warcraft_infrastructure_catalog_source_json::CatalogSource;

        pub(crate) fn model_factory() -> GameModel {
            let catalog_record = CatalogSource::from(()).try_read_catalog();
            let catalog_record = catalog_record.expect("the embedded catalog is readable");
            GameModel::from(Catalog::from(catalog_record))
        }
    }
}
