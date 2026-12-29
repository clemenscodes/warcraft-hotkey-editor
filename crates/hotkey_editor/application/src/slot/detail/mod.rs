mod level;
mod mark;
mod off_state;
mod replacement;

pub use level::LevelDetail;
pub use mark::DetailMark;
pub use off_state::OffStateDetail;
pub use replacement::ReplacementDetail;

use crate::coordinate::Coordinate;
use crate::grid::layout::GridLayout;
use crate::hotkey::HotkeyToken;
use crate::identity::ObjectIdentity;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotDetail {
    pub slot_identity: SlotIdentity,
    pub name: String,
    pub hotkey_token: Option<HotkeyToken>,
    pub research_token: Option<HotkeyToken>,
    pub position: Option<Coordinate>,
    pub research_position: Option<Coordinate>,
    pub off_state: Option<OffStateDetail>,
    pub levels: LevelDetail,
    pub replacement: Option<ReplacementDetail>,
    pub marks: BTreeSet<DetailMark>,
}

impl Layer for SlotDetail {
    type Layer = ApplicationLayer;
}

impl ReadModel for SlotDetail {}

impl SlotDetail {
    pub fn object_identity(&self) -> ObjectIdentity {
        self.slot_identity.object_identity()
    }

    pub fn maybe_effective_token(&self, grid_layout: &GridLayout) -> Option<HotkeyToken> {
        let layout_token = Self::maybe_layout_token(grid_layout, self.position);
        self.hotkey_token.or(layout_token)
    }

    pub fn maybe_effective_research_token(&self, grid_layout: &GridLayout) -> Option<HotkeyToken> {
        let position = self.research_position.or(self.position);
        let layout_token = Self::maybe_layout_token(grid_layout, position);
        self.research_token.or(layout_token)
    }

    pub fn has_mark(&self, detail_mark: DetailMark) -> bool {
        self.marks.contains(&detail_mark)
    }

    pub fn has_command(&self) -> bool {
        matches!(self.slot_identity, SlotIdentity::Command { .. })
    }

    pub fn has_off_slot(&self) -> bool {
        matches!(self.slot_identity, SlotIdentity::OffState { .. })
    }

    fn maybe_layout_token(
        grid_layout: &GridLayout,
        position: Option<Coordinate>,
    ) -> Option<HotkeyToken> {
        position.map(|coordinate| HotkeyToken::from(grid_layout.letter(coordinate)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinate::{Column, Row};
    use crate::hotkey::AbilityIdentity;

    mod fixture {
        use super::*;

        pub(super) fn detail_factory() -> SlotDetail {
            let command_identity = ObjectIdentity::from("CmdMove");
            SlotDetail {
                slot_identity: SlotIdentity::Command { command_identity },
                name: String::from("Move"),
                hotkey_token: None,
                research_token: None,
                position: None,
                research_position: None,
                off_state: None,
                levels: LevelDetail::default(),
                replacement: None,
                marks: BTreeSet::from([DetailMark::PassiveIcon]),
            }
        }
    }

    #[test]
    fn a_detail_describes_its_slot() {
        let detail = fixture::detail_factory();

        assert_eq!(detail.object_identity(), ObjectIdentity::from("CmdMove"));
        assert!(detail.has_command());
        assert!(!detail.has_off_slot());
        assert!(detail.has_mark(DetailMark::PassiveIcon));
        assert!(!detail.has_mark(DetailMark::InformationPurpose));
        let ability_identity = AbilityIdentity::from(ObjectIdentity::from("Adef"));
        let off_state_detail = SlotDetail {
            slot_identity: SlotIdentity::OffState { ability_identity },
            ..detail
        };
        assert!(!off_state_detail.has_command());
        assert!(off_state_detail.has_off_slot());
    }

    #[test]
    fn a_missing_key_is_the_letter_of_the_position() {
        let grid_layout = GridLayout::default();
        let position = Coordinate::from((Column::LeftEdge, Row::Top));
        let research_position = Coordinate::from((Column::LeftEdge, Row::Bottom));
        let detail = SlotDetail {
            position: Some(position),
            ..fixture::detail_factory()
        };
        let research_detail = SlotDetail {
            research_position: Some(research_position),
            ..detail.clone()
        };

        let token = HotkeyToken::from(grid_layout.letter(position));
        let research_token = HotkeyToken::from(grid_layout.letter(research_position));
        assert_eq!(detail.maybe_effective_token(&grid_layout), Some(token));
        assert_eq!(
            detail.maybe_effective_research_token(&grid_layout),
            Some(token)
        );
        let slot_token = research_detail.maybe_effective_research_token(&grid_layout);
        assert_eq!(slot_token, Some(research_token));
    }

    #[test]
    fn a_key_of_its_own_precedes_the_letter_of_the_position() {
        let grid_layout = GridLayout::default();
        let detail = SlotDetail {
            hotkey_token: Some(HotkeyToken::EscapeKey),
            research_token: Some(HotkeyToken::EscapeKey),
            position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
            ..fixture::detail_factory()
        };

        let tokens = [
            detail.maybe_effective_token(&grid_layout),
            detail.maybe_effective_research_token(&grid_layout),
        ];

        assert_eq!(tokens, [Some(HotkeyToken::EscapeKey); 2]);
        assert_eq!(
            fixture::detail_factory().maybe_effective_token(&grid_layout),
            None
        );
    }
}
