use tw_macro::tw;
classes! {
    base: tw![
        "text-xl",
        "leading-flush",
        "text-(--coordinate-color,var(--color-warcraft-text-primary))",
        "whitespace-nowrap",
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
        "desktop:text-(length:--coordinate-size,var(--text-xl))",
    ],
    wide_desktop: tw![
        "wide_desktop:text-(length:--coordinate-size,var(--text-xl))",
    ],
    widest_desktop: tw![
        "widest_desktop:text-(length:--coordinate-size,var(--text-xl))",
    ],
}
