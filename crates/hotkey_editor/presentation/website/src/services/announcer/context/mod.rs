use dioxus::prelude::{consume_context, use_context, use_context_provider};
use toast_application::announcer::Announcer;
use toast_infrastructure_queue_store_dioxus::QueueStore;

pub(crate) fn use_announcer() -> Announcer<QueueStore> {
    use_context()
}

pub(crate) fn consume_announcer() -> Announcer<QueueStore> {
    consume_context()
}

pub(crate) fn use_announcer_provider() -> Announcer<QueueStore> {
    use_context_provider(|| {
        let queue_store = QueueStore::from(());
        Announcer::from(queue_store)
    })
}
