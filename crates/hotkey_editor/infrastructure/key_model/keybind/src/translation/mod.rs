use hotkey_editor_application as editor;
use keybind_application as keybind;

pub(crate) trait Translation<Counterpart> {
    fn resolve_counterpart(&self) -> Counterpart;
}

impl<Source: Translation<Counterpart>, Counterpart> Translation<Vec<Counterpart>> for [Source] {
    fn resolve_counterpart(&self) -> Vec<Counterpart> {
        self.iter().map(Source::resolve_counterpart).collect()
    }
}

impl<Source: Translation<Counterpart>, Counterpart> Translation<Option<Counterpart>>
    for Option<Source>
{
    fn resolve_counterpart(&self) -> Option<Counterpart> {
        self.as_ref().map(Source::resolve_counterpart)
    }
}

impl Translation<keybind::identity::ObjectIdentity> for editor::identity::ObjectIdentity {
    fn resolve_counterpart(&self) -> keybind::identity::ObjectIdentity {
        keybind::identity::ObjectIdentity::new(self.text())
    }
}

impl Translation<editor::identity::ObjectIdentity> for keybind::identity::ObjectIdentity {
    fn resolve_counterpart(&self) -> editor::identity::ObjectIdentity {
        editor::identity::ObjectIdentity::new(self.text())
    }
}

impl Translation<keybind::hotkey::AbilityIdentity> for editor::hotkey::AbilityIdentity {
    fn resolve_counterpart(&self) -> keybind::hotkey::AbilityIdentity {
        keybind::hotkey::AbilityIdentity::from(self.object_identity().resolve_counterpart())
    }
}

impl Translation<keybind::key::KeyCode> for editor::key::KeyCode {
    fn resolve_counterpart(&self) -> keybind::key::KeyCode {
        let key_code = keybind::key::KeyCode::try_from(u32::from(*self));
        key_code.expect("both sides number the keys alike")
    }
}

impl Translation<keybind::hotkey::HotkeyToken> for editor::hotkey::HotkeyToken {
    fn resolve_counterpart(&self) -> keybind::hotkey::HotkeyToken {
        let key_code = editor::key::KeyCode::from(*self).resolve_counterpart();
        let hotkey_token = keybind::hotkey::HotkeyToken::try_from(key_code);
        hotkey_token.expect("both sides have the same tokens")
    }
}

impl Translation<keybind::layout::GridLayout> for editor::grid::layout::GridLayout {
    fn resolve_counterpart(&self) -> keybind::layout::GridLayout {
        let grid_layout = self.to_string().parse();
        grid_layout.expect("both sides read a layout alike")
    }
}

impl Translation<keybind::coordinate::Coordinate> for editor::coordinate::Coordinate {
    fn resolve_counterpart(&self) -> keybind::coordinate::Coordinate {
        let column = self.column().resolve_counterpart();
        let row = self.row().resolve_counterpart();
        keybind::coordinate::Coordinate::from((column, row))
    }
}

impl Translation<keybind::slot::SlotIdentity> for editor::slot::SlotIdentity {
    fn resolve_counterpart(&self) -> keybind::slot::SlotIdentity {
        match self {
            Self::Ability { ability_identity } => keybind::slot::SlotIdentity::Ability {
                ability_identity: ability_identity.resolve_counterpart(),
            },
            Self::OffState { ability_identity } => keybind::slot::SlotIdentity::OffState {
                ability_identity: ability_identity.resolve_counterpart(),
            },
            Self::Command { command_identity } => keybind::slot::SlotIdentity::Command {
                command_identity: command_identity.resolve_counterpart(),
            },
        }
    }
}

impl Translation<editor::hotkey::AbilityIdentity> for keybind::hotkey::AbilityIdentity {
    fn resolve_counterpart(&self) -> editor::hotkey::AbilityIdentity {
        editor::hotkey::AbilityIdentity::from(self.object_identity().resolve_counterpart())
    }
}

impl Translation<editor::key::KeyCode> for keybind::key::KeyCode {
    fn resolve_counterpart(&self) -> editor::key::KeyCode {
        let key_code = editor::key::KeyCode::try_from(u32::from(*self));
        key_code.expect("both sides number the keys alike")
    }
}

impl Translation<editor::hotkey::HotkeyToken> for keybind::hotkey::HotkeyToken {
    fn resolve_counterpart(&self) -> editor::hotkey::HotkeyToken {
        let key_code = keybind::key::KeyCode::from(*self).resolve_counterpart();
        let hotkey_token = editor::hotkey::HotkeyToken::try_from(key_code);
        hotkey_token.expect("both sides have the same tokens")
    }
}

impl Translation<editor::grid::layout::GridLayout> for keybind::layout::GridLayout {
    fn resolve_counterpart(&self) -> editor::grid::layout::GridLayout {
        let grid_layout = self.to_string().parse();
        grid_layout.expect("both sides read a layout alike")
    }
}

impl Translation<editor::coordinate::Coordinate> for keybind::coordinate::Coordinate {
    fn resolve_counterpart(&self) -> editor::coordinate::Coordinate {
        let column = self.column().resolve_counterpart();
        let row = self.row().resolve_counterpart();
        editor::coordinate::Coordinate::from((column, row))
    }
}

impl Translation<editor::slot::SlotIdentity> for keybind::slot::SlotIdentity {
    fn resolve_counterpart(&self) -> editor::slot::SlotIdentity {
        match self {
            Self::Ability { ability_identity } => editor::slot::SlotIdentity::Ability {
                ability_identity: ability_identity.resolve_counterpart(),
            },
            Self::OffState { ability_identity } => editor::slot::SlotIdentity::OffState {
                ability_identity: ability_identity.resolve_counterpart(),
            },
            Self::Command { command_identity } => editor::slot::SlotIdentity::Command {
                command_identity: command_identity.resolve_counterpart(),
            },
        }
    }
}

impl Translation<keybind::coordinate::Column> for editor::coordinate::Column {
    fn resolve_counterpart(&self) -> keybind::coordinate::Column {
        match self {
            Self::LeftEdge => keybind::coordinate::Column::LeftEdge,
            Self::LeftCenter => keybind::coordinate::Column::LeftCenter,
            Self::RightCenter => keybind::coordinate::Column::RightCenter,
            Self::RightEdge => keybind::coordinate::Column::RightEdge,
        }
    }
}

impl Translation<editor::coordinate::Column> for keybind::coordinate::Column {
    fn resolve_counterpart(&self) -> editor::coordinate::Column {
        match self {
            Self::LeftEdge => editor::coordinate::Column::LeftEdge,
            Self::LeftCenter => editor::coordinate::Column::LeftCenter,
            Self::RightCenter => editor::coordinate::Column::RightCenter,
            Self::RightEdge => editor::coordinate::Column::RightEdge,
        }
    }
}

impl Translation<keybind::coordinate::Row> for editor::coordinate::Row {
    fn resolve_counterpart(&self) -> keybind::coordinate::Row {
        match self {
            Self::Top => keybind::coordinate::Row::Top,
            Self::Middle => keybind::coordinate::Row::Middle,
            Self::Bottom => keybind::coordinate::Row::Bottom,
        }
    }
}

impl Translation<editor::coordinate::Row> for keybind::coordinate::Row {
    fn resolve_counterpart(&self) -> editor::coordinate::Row {
        match self {
            Self::Top => editor::coordinate::Row::Top,
            Self::Middle => editor::coordinate::Row::Middle,
            Self::Bottom => editor::coordinate::Row::Bottom,
        }
    }
}

impl Translation<keybind::command_card::GridRole> for editor::command_card::GridRole {
    fn resolve_counterpart(&self) -> keybind::command_card::GridRole {
        match self {
            Self::MainCommand => keybind::command_card::GridRole::MainCommand,
            Self::BuildMenu => keybind::command_card::GridRole::BuildMenu,
            Self::UprootedForm => keybind::command_card::GridRole::UprootedForm,
            Self::HeroSkillTree => keybind::command_card::GridRole::HeroSkillTree,
        }
    }
}

impl Translation<editor::command_card::GridRole> for keybind::command_card::GridRole {
    fn resolve_counterpart(&self) -> editor::command_card::GridRole {
        match self {
            Self::MainCommand => editor::command_card::GridRole::MainCommand,
            Self::BuildMenu => editor::command_card::GridRole::BuildMenu,
            Self::UprootedForm => editor::command_card::GridRole::UprootedForm,
            Self::HeroSkillTree => editor::command_card::GridRole::HeroSkillTree,
        }
    }
}

impl Translation<keybind::hotkey::ButtonRole> for editor::hotkey::ButtonRole {
    fn resolve_counterpart(&self) -> keybind::hotkey::ButtonRole {
        match self {
            Self::OnButton => keybind::hotkey::ButtonRole::OnButton,
            Self::OffButton => keybind::hotkey::ButtonRole::OffButton,
            Self::ResearchButton => keybind::hotkey::ButtonRole::ResearchButton,
        }
    }
}

impl Translation<keybind::slot::CardContext> for editor::slot::CardContext {
    fn resolve_counterpart(&self) -> keybind::slot::CardContext {
        match self {
            Self::CommandCard => keybind::slot::CardContext::CommandCard,
            Self::ResearchMenu => keybind::slot::CardContext::ResearchMenu,
        }
    }
}

impl Translation<keybind::grid::GridBehavior> for editor::grid::GridBehavior {
    fn resolve_counterpart(&self) -> keybind::grid::GridBehavior {
        match self {
            Self::CommandCard => keybind::grid::GridBehavior::CommandCard,
            Self::ResearchMenu => keybind::grid::GridBehavior::ResearchMenu,
            Self::AlternateForm => keybind::grid::GridBehavior::AlternateForm,
        }
    }
}

impl Translation<editor::key::letter::Letter> for keybind::key::letter::Letter {
    fn resolve_counterpart(&self) -> editor::key::letter::Letter {
        let letter = editor::key::letter::Letter::try_from(self.character());
        letter.expect("both sides have the same letters")
    }
}

impl Translation<keybind::hotkey::HotkeyTarget> for editor::hotkey::HotkeyTarget {
    fn resolve_counterpart(&self) -> keybind::hotkey::HotkeyTarget {
        match self {
            Self::AbilityButton {
                ability_identity,
                button_role,
            } => keybind::hotkey::HotkeyTarget::from((
                ability_identity.resolve_counterpart(),
                button_role.resolve_counterpart(),
            )),
            Self::Command { command_identity } => {
                keybind::hotkey::HotkeyTarget::from(command_identity.resolve_counterpart())
            }
        }
    }
}

impl Translation<keybind::grid::SlotSelection> for editor::grid::SlotSelection {
    fn resolve_counterpart(&self) -> keybind::grid::SlotSelection {
        let slot_identity = self.slot_identity.resolve_counterpart();
        keybind::grid::SlotSelection::from((slot_identity, self.card_context.resolve_counterpart()))
    }
}

impl Translation<keybind::grid::TierSelection> for editor::grid::TierSelection {
    fn resolve_counterpart(&self) -> keybind::grid::TierSelection {
        self.resolve_tier_indexes().fold(
            keybind::grid::TierSelection::default(),
            |tier_selection, (object_identity, tier_index)| {
                tier_selection.set_tier_index(object_identity.resolve_counterpart(), tier_index)
            },
        )
    }
}

impl Translation<editor::slot::IconPath> for keybind::slot::icon::IconPath {
    fn resolve_counterpart(&self) -> editor::slot::IconPath {
        match self {
            Self::CatalogIcon { path } => {
                editor::slot::IconPath::CatalogIcon { path: path.clone() }
            }
            Self::FileIcon { path } => editor::slot::IconPath::FileIcon { path: path.clone() },
        }
    }
}

impl Translation<editor::grid::tile::Tile> for keybind::grid::tile::Tile {
    fn resolve_counterpart(&self) -> editor::grid::tile::Tile {
        let marks = [
            (
                keybind::grid::tile::TileMark::Selection,
                editor::grid::tile::TileMark::Selection,
            ),
            (
                keybind::grid::tile::TileMark::HotkeyConflict,
                editor::grid::tile::TileMark::HotkeyConflict,
            ),
            (
                keybind::grid::tile::TileMark::PassiveBadge,
                editor::grid::tile::TileMark::PassiveBadge,
            ),
            (
                keybind::grid::tile::TileMark::DragHandle,
                editor::grid::tile::TileMark::DragHandle,
            ),
        ];
        let marks = marks.into_iter().filter(|(mark, _)| self.has_mark(*mark));
        editor::grid::tile::Tile {
            coordinate: self.coordinate().resolve_counterpart(),
            slot_identity: self.maybe_slot().resolve_counterpart(),
            name: String::from(self.name()),
            icon: self.maybe_icon().map(Translation::resolve_counterpart),
            hotkey_token: self.hotkey_token().resolve_counterpart(),
            marks: marks.map(|(_, tile_mark)| tile_mark).collect(),
        }
    }
}

impl Translation<editor::slot::detail::OffStateDetail> for keybind::slot::detail::OffStateDetail {
    fn resolve_counterpart(&self) -> editor::slot::detail::OffStateDetail {
        let description = keybind::text::description::Description::from(
            self.maybe_ubertip().unwrap_or_default(),
        );
        let text_lines = keybind::text::line::TextLines::from(&description);
        editor::slot::detail::OffStateDetail {
            name: self.maybe_name().map(String::from),
            description_lines: text_lines.into_iter().collect(),
            hotkey_token: self.maybe_hotkey_token().resolve_counterpart(),
        }
    }
}

impl Translation<editor::slot::detail::LevelDetail> for keybind::slot::detail::LevelDetail {
    fn resolve_counterpart(&self) -> editor::slot::detail::LevelDetail {
        editor::slot::detail::LevelDetail {
            names: self.names().to_vec(),
            ubertips: self.ubertips().to_vec(),
            icon_count: self.icon_count(),
        }
    }
}

impl Translation<editor::slot::detail::ReplacementDetail>
    for keybind::slot::detail::ReplacementDetail
{
    fn resolve_counterpart(&self) -> editor::slot::detail::ReplacementDetail {
        editor::slot::detail::ReplacementDetail {
            unit: self.unit().resolve_counterpart(),
            name: self.maybe_name().map(String::from),
            hotkey_token: self.maybe_hotkey_token().resolve_counterpart(),
        }
    }
}

impl Translation<editor::slot::detail::SlotDetail> for keybind::slot::detail::SlotDetail {
    fn resolve_counterpart(&self) -> editor::slot::detail::SlotDetail {
        let marks = [
            (
                keybind::slot::detail::DetailMark::PassiveIcon,
                editor::slot::detail::DetailMark::PassiveIcon,
            ),
            (
                keybind::slot::detail::DetailMark::InformationPurpose,
                editor::slot::detail::DetailMark::InformationPurpose,
            ),
        ];
        let marks = marks.into_iter().filter(|(mark, _)| self.has_mark(*mark));
        editor::slot::detail::SlotDetail {
            slot_identity: self.slot_identity().resolve_counterpart(),
            name: String::from(self.name()),
            hotkey_token: self.maybe_hotkey_token().resolve_counterpart(),
            research_token: self.maybe_research_token().resolve_counterpart(),
            position: self.maybe_position().resolve_counterpart(),
            research_position: self.maybe_research_position().resolve_counterpart(),
            off_state: self.maybe_off_state().map(Translation::resolve_counterpart),
            levels: self.levels().resolve_counterpart(),
            replacement: self
                .maybe_replacement()
                .map(Translation::resolve_counterpart),
            marks: marks.map(|(_, detail_mark)| detail_mark).collect(),
        }
    }
}

impl Translation<editor::collision::cross_unit::AffectedUnit>
    for keybind::collision::cross_unit_report::AffectedUnit
{
    fn resolve_counterpart(&self) -> editor::collision::cross_unit::AffectedUnit {
        let slot_identities = self.colliding_slots().iter();
        editor::collision::cross_unit::AffectedUnit {
            unit_identity: self.unit_identity().resolve_counterpart(),
            slot_identities: slot_identities
                .map(|colliding_slot| colliding_slot.slot_identity().resolve_counterpart())
                .collect(),
        }
    }
}

impl Translation<editor::collision::cross_unit::SharedSlot>
    for keybind::collision::cross_unit_report::SharedSlot
{
    fn resolve_counterpart(&self) -> editor::collision::cross_unit::SharedSlot {
        editor::collision::cross_unit::SharedSlot {
            slot_identity: self.slot_identity().resolve_counterpart(),
            unit_identities: self.unit_identities().resolve_counterpart(),
        }
    }
}

impl Translation<editor::collision::cross_unit::PositionGroup>
    for keybind::collision::cross_unit_report::PositionGroup
{
    fn resolve_counterpart(&self) -> editor::collision::cross_unit::PositionGroup {
        editor::collision::cross_unit::PositionGroup {
            coordinate: self.coordinate().resolve_counterpart(),
            grid_role: self.grid_role().resolve_counterpart(),
            shared_slots: self.shared_slots().resolve_counterpart(),
            affected_units: self.affected_units().resolve_counterpart(),
        }
    }
}

impl Translation<editor::collision::cross_unit::CrossUnitReport>
    for keybind::collision::cross_unit_report::CrossUnitCollisionReport
{
    fn resolve_counterpart(&self) -> editor::collision::cross_unit::CrossUnitReport {
        editor::collision::cross_unit::CrossUnitReport {
            position_groups: self.position_groups().resolve_counterpart(),
        }
    }
}

impl Translation<editor::collision::unit::PositionCollision>
    for keybind::collision::unit_report::PositionCollision
{
    fn resolve_counterpart(&self) -> editor::collision::unit::PositionCollision {
        editor::collision::unit::PositionCollision {
            grid_role: self.grid_role().resolve_counterpart(),
            coordinate: self.coordinate().resolve_counterpart(),
            slot_identities: self.slot_identities().resolve_counterpart(),
        }
    }
}

impl Translation<editor::collision::unit::HotkeyCollision>
    for keybind::collision::unit_report::HotkeyCollision
{
    fn resolve_counterpart(&self) -> editor::collision::unit::HotkeyCollision {
        editor::collision::unit::HotkeyCollision {
            grid_role: self.grid_role().resolve_counterpart(),
            letter: self.letter().resolve_counterpart(),
            slot_identities: self.slot_identities().resolve_counterpart(),
        }
    }
}

impl Translation<editor::collision::unit::UnitConflict>
    for keybind::collision::unit_report::UnitCollisions
{
    fn resolve_counterpart(&self) -> editor::collision::unit::UnitConflict {
        editor::collision::unit::UnitConflict {
            unit_identity: self.unit_identity().resolve_counterpart(),
            position_collisions: self.position_collisions().resolve_counterpart(),
            hotkey_collisions: self.hotkey_collisions().resolve_counterpart(),
        }
    }
}

impl Translation<editor::collision::unit::UnitReport>
    for keybind::collision::unit_report::UnitCollisionReport
{
    fn resolve_counterpart(&self) -> editor::collision::unit::UnitReport {
        editor::collision::unit::UnitReport {
            conflicts: self.units().resolve_counterpart(),
        }
    }
}

impl Translation<editor::collision::CollisionSummary> for keybind::collision::CollisionSummary {
    fn resolve_counterpart(&self) -> editor::collision::CollisionSummary {
        editor::collision::CollisionSummary {
            group_count: self.group_count(),
            position_count: self.position_count(),
            hotkey_count: self.hotkey_count(),
        }
    }
}

impl Translation<editor::resolution::MoveReason> for keybind::conflict::plan::MoveReason {
    fn resolve_counterpart(&self) -> editor::resolution::MoveReason {
        match self {
            Self::Fight { anchor, carriers } => editor::resolution::MoveReason::Fight {
                anchor: anchor.resolve_counterpart(),
                carriers: carriers.identities().resolve_counterpart(),
            },
            Self::Spill { source } => editor::resolution::MoveReason::Spill {
                source: source.resolve_counterpart(),
            },
            Self::Swap { counterpart } => editor::resolution::MoveReason::Swap {
                counterpart: counterpart.resolve_counterpart(),
            },
            Self::GapPull { source } => editor::resolution::MoveReason::GapPull {
                source: source.resolve_counterpart(),
            },
        }
    }
}

impl Translation<editor::resolution::PlannedMove> for keybind::conflict::plan::PlannedMove {
    fn resolve_counterpart(&self) -> editor::resolution::PlannedMove {
        editor::resolution::PlannedMove {
            slot_identity: self.node_identity().slot_identity().resolve_counterpart(),
            source: self.source().resolve_counterpart(),
            target: self.target().resolve_counterpart(),
            carriers: self.carriers().identities().resolve_counterpart(),
            reason: self.reason().resolve_counterpart(),
        }
    }
}

impl Translation<editor::resolution::UnresolvedSlot> for keybind::conflict::plan::UnresolvedSlot {
    fn resolve_counterpart(&self) -> editor::resolution::UnresolvedSlot {
        editor::resolution::UnresolvedSlot {
            slot_identity: self.node_identity().slot_identity().resolve_counterpart(),
            coordinate: self.coordinate().resolve_counterpart(),
            carriers: self.carriers().identities().resolve_counterpart(),
        }
    }
}

impl Translation<editor::resolution::ResolutionPlan> for keybind::conflict::plan::CascadePlan {
    fn resolve_counterpart(&self) -> editor::resolution::ResolutionPlan {
        editor::resolution::ResolutionPlan {
            moves: self.moves().resolve_counterpart(),
            unresolved_slots: self.unresolved_slots().resolve_counterpart(),
        }
    }
}

impl Translation<editor::command_card::CommandGrid> for keybind::command_card::CommandGrid {
    fn resolve_counterpart(&self) -> editor::command_card::CommandGrid {
        let slot_identities = self.slot_identities();
        editor::command_card::CommandGrid {
            grid_role: self.grid_role().resolve_counterpart(),
            slot_identities: slot_identities
                .map(|slot_identity| slot_identity.resolve_counterpart())
                .collect(),
        }
    }
}

impl Translation<editor::command_card::UnitGrids> for keybind::command_card::UnitGrids {
    fn resolve_counterpart(&self) -> editor::command_card::UnitGrids {
        editor::command_card::UnitGrids {
            unit_identity: self.unit_identity().resolve_counterpart(),
            command_grids: self.command_grids().resolve_counterpart(),
        }
    }
}

impl Translation<editor::template::TemplatePreview> for keybind::template::TemplatePreview {
    fn resolve_counterpart(&self) -> editor::template::TemplatePreview {
        let template = self.template();
        editor::template::TemplatePreview {
            name: String::from(template.name()),
            description: String::from(template.description()),
            text: String::from(template.text()),
            grid_layout: self.grid_layout().resolve_counterpart(),
            command_tiles: self.command_grid().tiles().resolve_counterpart(),
            research_tiles: self.research_grid().tiles().resolve_counterpart(),
        }
    }
}

impl Translation<editor::system_hotkey::SystemHotkey> for keybind::system_hotkey::SystemHotkey {
    fn resolve_counterpart(&self) -> editor::system_hotkey::SystemHotkey {
        editor::system_hotkey::SystemHotkey {
            section: self.section().resolve_counterpart(),
            comment: String::from(self.comment()),
            class: self.class().resolve_counterpart(),
        }
    }
}

impl Translation<editor::system_hotkey::SystemHotkeyClass>
    for keybind::system_hotkey::SystemHotkeyClass
{
    fn resolve_counterpart(&self) -> editor::system_hotkey::SystemHotkeyClass {
        match self {
            Self::Menu => editor::system_hotkey::SystemHotkeyClass::Menu,
            Self::ControlGroup => editor::system_hotkey::SystemHotkeyClass::ControlGroup,
            Self::Game => editor::system_hotkey::SystemHotkeyClass::Game,
            Self::Camera => editor::system_hotkey::SystemHotkeyClass::Camera,
            Self::Observer => editor::system_hotkey::SystemHotkeyClass::Observer,
            Self::Replay => editor::system_hotkey::SystemHotkeyClass::Replay,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_returns_from_its_translation() {
        use editor::coordinate::Column as Counterpart;

        for value in [
            Counterpart::LeftEdge,
            Counterpart::LeftCenter,
            Counterpart::RightCenter,
            Counterpart::RightEdge,
        ] {
            let translation: keybind::coordinate::Column = value.resolve_counterpart();

            let counterpart: Counterpart = translation.resolve_counterpart();

            assert_eq!(counterpart, value);
        }
    }

    #[test]
    fn a_row_returns_from_its_translation() {
        use editor::coordinate::Row as Counterpart;

        for value in [Counterpart::Top, Counterpart::Middle, Counterpart::Bottom] {
            let translation: keybind::coordinate::Row = value.resolve_counterpart();

            let counterpart: Counterpart = translation.resolve_counterpart();

            assert_eq!(counterpart, value);
        }
    }

    #[test]
    fn a_grid_role_returns_from_its_translation() {
        use editor::command_card::GridRole as Counterpart;

        for value in [
            Counterpart::MainCommand,
            Counterpart::BuildMenu,
            Counterpart::UprootedForm,
            Counterpart::HeroSkillTree,
        ] {
            let translation: keybind::command_card::GridRole = value.resolve_counterpart();

            let counterpart: Counterpart = translation.resolve_counterpart();

            assert_eq!(counterpart, value);
        }
    }

    #[test]
    fn a_slot_returns_from_its_translation() {
        let object_identity = editor::identity::ObjectIdentity::from("Adef");
        let ability_identity = editor::hotkey::AbilityIdentity::from(object_identity);
        for slot_identity in [
            editor::slot::SlotIdentity::Ability { ability_identity },
            editor::slot::SlotIdentity::OffState { ability_identity },
            editor::slot::SlotIdentity::Command {
                command_identity: object_identity,
            },
        ] {
            let translation: keybind::slot::SlotIdentity = slot_identity.resolve_counterpart();

            let counterpart: editor::slot::SlotIdentity = translation.resolve_counterpart();

            assert_eq!(counterpart, slot_identity);
        }
    }

    #[test]
    fn a_target_has_the_role_of_its_button() {
        let object_identity = editor::identity::ObjectIdentity::from("Adef");
        let ability_identity = editor::hotkey::AbilityIdentity::from(object_identity);
        let button_roles = [
            (
                editor::hotkey::ButtonRole::OnButton,
                keybind::hotkey::ButtonRole::OnButton,
            ),
            (
                editor::hotkey::ButtonRole::OffButton,
                keybind::hotkey::ButtonRole::OffButton,
            ),
            (
                editor::hotkey::ButtonRole::ResearchButton,
                keybind::hotkey::ButtonRole::ResearchButton,
            ),
        ];
        for (button_role, counterpart) in button_roles {
            let target = editor::hotkey::HotkeyTarget::from((ability_identity, button_role));

            let translation: keybind::hotkey::HotkeyTarget = target.resolve_counterpart();

            let target = keybind::hotkey::HotkeyTarget::from((
                ability_identity.resolve_counterpart(),
                counterpart,
            ));
            assert_eq!(translation, target);
        }
        let command_target = editor::hotkey::HotkeyTarget::from(object_identity);
        let translation: keybind::hotkey::HotkeyTarget = command_target.resolve_counterpart();
        let object_identity: keybind::identity::ObjectIdentity = object_identity
            .resolve_counterpart();
        assert_eq!(
            translation,
            keybind::hotkey::HotkeyTarget::from(object_identity)
        );
    }

    #[test]
    fn an_icon_has_the_origin_of_its_path() {
        use editor::slot::IconPath as Counterpart;
        use keybind::slot::icon::IconPath;

        let path = String::from("icon.blp");
        let icons = [
            IconPath::CatalogIcon { path: path.clone() },
            IconPath::FileIcon { path: path.clone() },
        ];

        let translations = icons.map(|icon| icon.resolve_counterpart());

        let catalog_icon = Counterpart::CatalogIcon { path: path.clone() };
        let file_icon = Counterpart::FileIcon { path };
        assert_eq!(translations, [catalog_icon, file_icon]);
    }
}
