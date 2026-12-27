use crate::persistence::onboarding_persistence::OnboardingPersistence;
use crate::services::viewport::use_is_pager_viewport;
use dioxus::prelude::{Callback, WritableExt, use_signal};

pub(super) struct BurgerOnboardingPresentation {
    pub(super) open: bool,
    pub(super) on_open_change: Callback<bool>,
}

pub(super) fn use_burger_onboarding() -> BurgerOnboardingPresentation {
    let pager_viewport = use_is_pager_viewport();
    let mut open_signal =
        use_signal::<bool>(move || pager_viewport && !OnboardingPersistence::has_been_seen());
    let open = open_signal();
    let on_open_change = Callback::new(move |is_open: bool| open_signal.set(is_open));
    BurgerOnboardingPresentation {
        open,
        on_open_change,
    }
}
