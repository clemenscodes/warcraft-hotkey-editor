use crate::editor_history::EditorHistory;
use domain_driven_design_application::port::DrivenPort;

pub trait HistoryRepository: DrivenPort {
    type RepositoryError;

    fn try_read_history(&self) -> Result<EditorHistory, Self::RepositoryError>;

    fn try_save_history(&self, editor_history: EditorHistory) -> Result<(), Self::RepositoryError>;
}
