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
        "phone:text-(length:--grid-heading-size,var(--text-sm))",
    ],
    tablet: tw![
        "tablet:text-(length:--grid-heading-size,var(--text-sm))",
    ],
    laptop: tw![
        "laptop:text-(length:--grid-heading-size,var(--text-sm))",
    ],
    desktop: tw![
        "desktop:text-lg",
    ],
    wide_desktop: tw![
        "wide_desktop:text-xl",
    ],
    widest_desktop: tw![
        "widest_desktop:text-2xl",
    ],
}
