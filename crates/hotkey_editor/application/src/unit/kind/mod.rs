use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitKind {
    #[default]
    Soldier,
    Worker,
    Hero,
    Structure,
}

impl Layer for UnitKind {
    type Layer = ApplicationLayer;
}

impl UnitKind {
    pub fn category_label(&self) -> &'static str {
        match self {
            Self::Hero => "Heroes",
            Self::Soldier => "Units",
            Self::Worker => "Workers",
            Self::Structure => "Buildings",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_has_the_label_of_its_category() {
        let kinds = [
            UnitKind::Hero,
            UnitKind::Soldier,
            UnitKind::Worker,
            UnitKind::Structure,
        ];

        let labels = kinds.map(|kind| kind.category_label());

        assert_eq!(labels, ["Heroes", "Units", "Workers", "Buildings"]);
    }
}
