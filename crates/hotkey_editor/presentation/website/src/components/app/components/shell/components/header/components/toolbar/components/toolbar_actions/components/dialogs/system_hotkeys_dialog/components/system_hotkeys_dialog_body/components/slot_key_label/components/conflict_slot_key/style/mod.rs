use tw_macro::tw;

classes! {
    base: tw![
        "uppercase",
        "tracking-label",
        "text-(length:--slot-key-size,var(--text-4xl))",
        "leading-none",
        "whitespace-nowrap",
        "text-warcraft-danger",
        "[--glow-color:var(--color-warcraft-danger)]",
        "text-glow",
    ],
    phone: tw![
        "phone:text-(length:--slot-key-size,var(--text-xs))",
        "phone:tracking-snug",
    ],
    tablet: tw![
        "tablet:text-(length:--slot-key-size,var(--text-xs))",
        "tablet:tracking-snug",
    ],
    laptop: tw![
        "laptop:text-(length:--slot-key-size,var(--text-xs))",
        "laptop:tracking-snug",
    ],
    desktop: tw![
        "desktop:text-(length:--slot-key-size,var(--text-xs))",
        "desktop:tracking-snug",
    ],
    wide_desktop: tw![
        "wide_desktop:text-(length:--slot-key-size,var(--text-xs))",
        "wide_desktop:tracking-snug",
    ],
    widest_desktop: tw![
        "widest_desktop:text-(length:--slot-key-size,var(--text-xs))",
        "widest_desktop:tracking-snug",
    ],
}
