use tw_macro::tw;
classes! {
    base: tw![
        "text-xl",
        "text-warcraft-text-primary",
        "whitespace-normal",
        "leading-flush",
    ],
    phone: tw![
        "phone:text-[1.35em]",
    ],
    tablet: tw![
        "tablet:text-[1.35em]",
    ],
    laptop: tw![
        "laptop:text-[1.35em]",
    ],
    desktop: tw![
        "desktop:text-(length:--unit-name-size,var(--text-xl))",
    ],
    wide_desktop: tw![
        "wide_desktop:text-(length:--unit-name-size,var(--text-xl))",
    ],
    widest_desktop: tw![
        "widest_desktop:text-(length:--unit-name-size,var(--text-xl))",
    ],
}
