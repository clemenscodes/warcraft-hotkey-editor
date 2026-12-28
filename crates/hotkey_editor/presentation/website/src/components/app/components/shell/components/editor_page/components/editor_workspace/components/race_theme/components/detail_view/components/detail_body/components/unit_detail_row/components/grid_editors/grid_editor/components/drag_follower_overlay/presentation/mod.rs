use super::components::drag_follower_ghost::FollowerPresentation;
use super::model::DragFollowerOverlayModel;
use dioxus::prelude::ReadableExt;

pub(super) fn use_drag_follower_overlay(
    props: &DragFollowerOverlayModel,
) -> Option<FollowerPresentation> {
    let activity = if props.visibility {
        props.drag_follower.read().clone()
    } else {
        None
    };
    activity.as_ref().map(FollowerPresentation::from)
}
