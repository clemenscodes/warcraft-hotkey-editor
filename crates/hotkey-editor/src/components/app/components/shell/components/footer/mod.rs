pub mod components;
mod data;
mod presentation;
mod style;

use components::credit_line::CreditLine;
use components::disclaimer_text::DisclaimerText;
use components::footer_scroll_tuck::FooterScrollTuck;
use components::separator_dot::SeparatorDot;
use components::source_link::SourceLink;
use components::supported_warcraft_version::SupportedWarcraftVersion;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_footer_scrolled_away;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn Footer() -> Element {
    let scrolled_away = use_footer_scrolled_away();
    let credit = data::CREDIT;
    let lead = credit.lead;
    let tail = credit.tail;
    let heart = credit.heart;
    let supported_warcraft_version = data::SUPPORTED_WARCRAFT_VERSION;
    let version_label = supported_warcraft_version.label;
    let version = supported_warcraft_version.version;
    rsx! {
        footer {
            class: CLASS,
            CreditLine {
                lead,
                tail,
                heart,
            }
            for (index, link) in data::LINKS.iter().enumerate() {
                if index > 0 {
                    SeparatorDot {}
                }
                SourceLink {
                    label: link.label,
                    href: link.href,
                    icon: link.icon,
                }
            }
            SeparatorDot {}
            SupportedWarcraftVersion {
                label: version_label,
                version,
            }
            DisclaimerText {
                text: data::DISCLAIMER,
            }
            if scrolled_away {
                FooterScrollTuck {}
            }
        }
    }
}

assert_component!(Footer);
