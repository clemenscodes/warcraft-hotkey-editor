use crate::components::app::components::shell::components::resolve_page::presentation::{
    MiniGridPosition, MoveView, ReasonKind,
};

pub(super) struct MovePanelPresentation {
    pub(super) reason_kind: ReasonKind,
    pub(super) reason_label: String,
    pub(super) origin_positions: Vec<MiniGridPosition>,
    pub(super) target_positions: Vec<MiniGridPosition>,
}

impl From<&MoveView> for MovePanelPresentation {
    fn from(move_view: &MoveView) -> Self {
        let mover = move_view.mover();
        let reason = move_view.reason();
        let reason_category = reason.category();
        let reason_kind = ReasonKind::from(reason_category);
        let reason_label = reason.label().to_owned();
        let has_swap = reason.has_swap();
        let origin_coordinate = move_view.origin_coordinate();
        let target_coordinate = move_view.target_coordinate();
        let mover_icon_address = mover.icon_address().map(str::to_owned);
        let origin_mover_address = mover_icon_address.clone();
        let mover_origin_position = MiniGridPosition::from((
            origin_coordinate,
            origin_mover_address,
        ));
        let target_mover_address = mover_icon_address.clone();
        let mover_target_position = MiniGridPosition::from((
            target_coordinate,
            target_mover_address,
        ));
        let mut origin_positions: Vec<MiniGridPosition> = vec![mover_origin_position];
        let mut target_positions: Vec<MiniGridPosition> = vec![mover_target_position];
        let maybe_partner_ability = reason.partner_ability();
        if let Some(anchor_ability) = maybe_partner_ability {
            let anchor_address_reference = anchor_ability.icon_address();
            let anchor_icon_address = anchor_address_reference.map(str::to_owned);
            let target_anchor_address = anchor_icon_address.clone();
            let anchor_target_position = MiniGridPosition::from((
                origin_coordinate,
                target_anchor_address,
            ));
            target_positions.push(anchor_target_position);
            if has_swap {
                let anchor_origin_position = MiniGridPosition::from((
                    target_coordinate,
                    anchor_icon_address,
                ));
                origin_positions.push(anchor_origin_position);
            }
        }
        Self {
            reason_kind,
            reason_label,
            origin_positions,
            target_positions,
        }
    }
}
