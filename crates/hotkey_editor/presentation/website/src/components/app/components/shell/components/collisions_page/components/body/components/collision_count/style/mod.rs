use tw_macro::tw;
classes! {
    base: tw![
        "text-xl",
        "text-warcraft-gold",
        "text-shadow-drop",
        "whitespace-nowrap",
        "flex-none",
    ],
    phone: tw![
        "phone:text-[0.9em]",
    ],
    tablet: tw![
        "tablet:text-[0.9em]",
    ],
    laptop: tw![
        "laptop:text-[0.9em]",
    ],
    desktop: tw![
        "desktop:text-(length:--collision-count-size,var(--text-xl))",
    ],
    wide_desktop: tw![
        "wide_desktop:text-(length:--collision-count-size,var(--text-xl))",
    ],
    widest_desktop: tw![
        "widest_desktop:text-(length:--collision-count-size,var(--text-xl))",
    ],
}
