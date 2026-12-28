use tw_macro::tw;
classes! {
    base: tw![
        "text-md",
        "uppercase",
        "tracking-heading",
        "font-normal",
        "text-(--race-color,var(--color-warcraft-gold))",
        "text-shadow-drop",
    ],
    phone: tw![
        "phone:text-sm",
    ],
    tablet: tw![
        "tablet:text-sm",
    ],
    laptop: tw![
        "laptop:text-lg",
    ],
    desktop: tw![
        "desktop:text-lg",
    ],
    wide_desktop: tw![
        "wide_desktop:text-2xl",
    ],
    widest_desktop: tw![
        "widest_desktop:text-3xl",
    ],
}
