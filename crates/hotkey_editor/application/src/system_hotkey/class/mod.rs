use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SystemHotkeyClass {
    Menu,
    ControlGroup,
    Game,
    Camera,
    Observer,
    Replay,
}

impl Layer for SystemHotkeyClass {
    type Layer = ApplicationLayer;
}

impl SystemHotkeyClass {
    pub fn file_line(&self) -> &'static str {
        match self {
            Self::Menu => "MenuCommand=1",
            Self::ControlGroup => "CtrlGroupCommand=1",
            Self::Game => "GameCommand=1",
            Self::Camera => "CameraCommand=1",
            Self::Observer => "ObserverCommand=1",
            Self::Replay => "ReplayCommand=1",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_has_the_line_of_the_file_that_sets_it() {
        let classes = [
            SystemHotkeyClass::Menu,
            SystemHotkeyClass::ControlGroup,
            SystemHotkeyClass::Game,
            SystemHotkeyClass::Camera,
            SystemHotkeyClass::Observer,
            SystemHotkeyClass::Replay,
        ];

        let file_lines = classes.map(|class| class.file_line());

        assert_eq!(
            file_lines,
            [
                "MenuCommand=1",
                "CtrlGroupCommand=1",
                "GameCommand=1",
                "CameraCommand=1",
                "ObserverCommand=1",
                "ReplayCommand=1"
            ]
        );
    }
}
