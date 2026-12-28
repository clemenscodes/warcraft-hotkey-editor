use tw_macro::tw;
classes! {
    base: tw![
        "text-2xl",
        "uppercase",
        "tracking-heading",
        "text-warcraft-gold",
        "text-shadow-drop",
    ],
    phone: tw![
        "phone:text-base",
        "phone:whitespace-nowrap",
    ],
    tablet: tw![
        "tablet:whitespace-nowrap",
        "tablet:text-xl",
    ],
    laptop: tw![
        "laptop:whitespace-nowrap",
        "laptop:text-2xl",
    ],
    desktop: tw![
        "desktop:text-2xl",
        "desktop:whitespace-nowrap",
    ],
    wide_desktop: tw![
        "wide_desktop:text-3xl",
        "wide_desktop:whitespace-nowrap",
    ],
    widest_desktop: tw![
        "widest_desktop:text-4xl",
        "widest_desktop:whitespace-nowrap",
    ],
}
