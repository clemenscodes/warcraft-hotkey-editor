use crate::services::navigation::navigation_snapshot::NavigationSnapshot;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavigationHistoryMode {
    Push,
    Replace,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NavigationCommand {
    snapshot: NavigationSnapshot,
    history_mode: NavigationHistoryMode,
}

impl From<(NavigationSnapshot, NavigationHistoryMode)> for NavigationCommand {
    fn from((snapshot, history_mode): (NavigationSnapshot, NavigationHistoryMode)) -> Self {
        Self {
            snapshot,
            history_mode,
        }
    }
}

impl NavigationCommand {
    pub fn snapshot(&self) -> &NavigationSnapshot {
        &self.snapshot
    }

    pub fn history_mode(&self) -> NavigationHistoryMode {
        self.history_mode
    }
}
