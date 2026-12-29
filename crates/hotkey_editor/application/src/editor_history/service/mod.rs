mod redo;
mod snapshot_record;
mod undo;

pub use redo::Redo;
pub use snapshot_record::SnapshotRecord;
pub use undo::Undo;

use crate::editor_history::{EditorSnapshot, HistoryRepository};
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HistoryService<Repository> {
    repository: Repository,
}

impl<Repository> Layer for HistoryService<Repository> {
    type Layer = ApplicationLayer;
}

impl<Repository> ApplicationService for HistoryService<Repository> {}

impl<Repository> From<Repository> for HistoryService<Repository> {
    fn from(repository: Repository) -> Self {
        Self { repository }
    }
}

impl<Repository: HistoryRepository> SynchronousCommandHandler<SnapshotRecord>
    for HistoryService<Repository>
{
    type Outcome = Result<(), Repository::RepositoryError>;

    fn dispatch_command(&self, command: SnapshotRecord) -> Self::Outcome {
        let Self { repository } = self;
        let editor_history = repository.try_read_history()?;
        repository.try_save_history(editor_history.record_snapshot(command.snapshot))
    }
}

impl<Repository: HistoryRepository> SynchronousCommandHandler<Undo> for HistoryService<Repository> {
    type Outcome = Result<Option<EditorSnapshot>, Repository::RepositoryError>;

    fn dispatch_command(&self, _: Undo) -> Self::Outcome {
        let Self { repository } = self;
        let editor_history = repository.try_read_history()?;
        if !editor_history.has_undo_snapshot() {
            return Ok(None);
        }
        let editor_history = editor_history.resolve_undo();
        let snapshot = editor_history.present_snapshot();
        repository.try_save_history(editor_history)?;
        Ok(Some(snapshot))
    }
}

impl<Repository: HistoryRepository> SynchronousCommandHandler<Redo> for HistoryService<Repository> {
    type Outcome = Result<Option<EditorSnapshot>, Repository::RepositoryError>;

    fn dispatch_command(&self, _: Redo) -> Self::Outcome {
        let Self { repository } = self;
        let editor_history = repository.try_read_history()?;
        if !editor_history.has_redo_snapshot() {
            return Ok(None);
        }
        let editor_history = editor_history.resolve_redo();
        let snapshot = editor_history.present_snapshot();
        repository.try_save_history(editor_history)?;
        Ok(Some(snapshot))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::custom_keys::KeysText;
    use crate::editor_history::EditorHistory;
    use crate::grid::layout::GridLayout;
    use domain_driven_design_application::adapter::Adapter;
    use domain_driven_design_application::layer::InfrastructureLayer;
    use domain_driven_design_application::port::{DrivenPort, Port};
    use std::cell::RefCell;

    #[derive(Debug, PartialEq, Eq)]
    enum ErrorFixture {
        Absence,
        Lock,
    }

    struct RepositoryFixture {
        editor_history: RefCell<Option<EditorHistory>>,
        lock: bool,
    }

    impl Layer for RepositoryFixture {
        type Layer = InfrastructureLayer;
    }

    impl Adapter for RepositoryFixture {}

    impl Port for RepositoryFixture {}

    impl DrivenPort for RepositoryFixture {}

    impl HistoryRepository for RepositoryFixture {
        type RepositoryError = ErrorFixture;

        fn try_read_history(&self) -> Result<EditorHistory, ErrorFixture> {
            let editor_history = self.editor_history.borrow().clone();
            editor_history.ok_or(ErrorFixture::Absence)
        }

        fn try_save_history(&self, editor_history: EditorHistory) -> Result<(), ErrorFixture> {
            if self.lock {
                return Err(ErrorFixture::Lock);
            }
            self.editor_history.replace(Some(editor_history));
            Ok(())
        }
    }

    fn snapshot_factory(text: &str) -> EditorSnapshot {
        EditorSnapshot {
            keys_text: KeysText::from(text),
            grid_layout: GridLayout::default(),
        }
    }

    fn service_factory(
        editor_history: Option<EditorHistory>,
        lock: bool,
    ) -> HistoryService<RepositoryFixture> {
        HistoryService::from(RepositoryFixture {
            editor_history: RefCell::new(editor_history),
            lock,
        })
    }

    #[test]
    fn an_undo_and_a_redo_restore_the_snapshots_of_a_record() {
        let present_snapshot = snapshot_factory("[AHbz]");
        let history = EditorHistory::default().replace_present_snapshot(present_snapshot.clone());
        let service = service_factory(Some(history), false);
        let snapshot = snapshot_factory("[AHds]");
        let record = SnapshotRecord {
            snapshot: snapshot.clone(),
        };

        let record_outcome = service.dispatch_command(record);

        assert_eq!(record_outcome, Ok(()));
        assert_eq!(service.dispatch_command(Undo), Ok(Some(present_snapshot)));
        assert_eq!(service.dispatch_command(Undo), Ok(None));
        assert_eq!(service.dispatch_command(Redo), Ok(Some(snapshot)));
        assert_eq!(service.dispatch_command(Redo), Ok(None));
    }

    #[test]
    fn a_history_reads_the_same_from_its_text() {
        let editor_history = EditorHistory::default()
            .record_snapshot(snapshot_factory("[AHbz]"))
            .record_snapshot(snapshot_factory("[AHds]"))
            .resolve_undo();

        let text = editor_history.to_string();

        assert_eq!(EditorHistory::from(text.as_str()), editor_history);
    }

    #[test]
    fn a_repository_that_fails_ends_every_command() {
        let history = EditorHistory::default()
            .record_snapshot(snapshot_factory("[AHbz]"))
            .record_snapshot(snapshot_factory("[AHds]"))
            .resolve_undo();
        let services = [
            service_factory(None, false),
            service_factory(Some(history), true),
        ];

        let errors = services.map(|service| {
            let record = SnapshotRecord {
                snapshot: snapshot_factory(""),
            };
            [
                service.dispatch_command(record).err(),
                service.dispatch_command(Undo).err(),
                service.dispatch_command(Redo).err(),
            ]
        });

        let absences = [const { Some(ErrorFixture::Absence) }; 3];
        let locks = [const { Some(ErrorFixture::Lock) }; 3];
        assert_eq!(errors, [absences, locks]);
    }
}
