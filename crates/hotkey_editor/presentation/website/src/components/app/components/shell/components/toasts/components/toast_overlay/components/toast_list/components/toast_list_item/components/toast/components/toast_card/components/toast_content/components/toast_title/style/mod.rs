use tw_macro::tw;

classes! {
    base: tw![
        "text-2xl",
        "leading-title",
        "uppercase",
        "tracking-heading",
        "text-shadow-drop",
        "text-(--toast-title)",
    ],
    phone: tw![
        "phone:text-lg",
    ],
    tablet: tw![
        "tablet:text-lg",
    ],
    laptop: tw![
        "laptop:text-lg",
    ],
}
