use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SlotGroup {
    Inventory,
    HeroSelection,
    ControlGroup,
}

impl Layer for SlotGroup {
    type Layer = ApplicationLayer;
}

impl SlotGroup {
    pub const INVENTORY_COLUMN_COUNT: usize = 2;
    pub const INVENTORY_ROW_COUNT: usize = 3;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_inventory_has_two_columns_and_three_rows() {
        let slot_count = SlotGroup::INVENTORY_COLUMN_COUNT * SlotGroup::INVENTORY_ROW_COUNT;

        assert_eq!(slot_count, 6);
        assert_eq!(SlotGroup::INVENTORY_ROW_COUNT, 3);
    }
}
