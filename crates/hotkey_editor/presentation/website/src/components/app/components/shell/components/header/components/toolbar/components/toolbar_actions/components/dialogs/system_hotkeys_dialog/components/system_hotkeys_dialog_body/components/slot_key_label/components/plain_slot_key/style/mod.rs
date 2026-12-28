use tw_macro::tw;

classes! {
    base: tw![
        "uppercase",
        "tracking-label",
        "text-(length:--slot-key-size,var(--text-4xl))",
        "leading-none",
        "whitespace-nowrap",
        "text-warcraft-gold",
        "text-shadow-glow",
    ],
    phone: tw![
        "phone:text-(length:--slot-key-size,var(--text-sm))",
        "phone:tracking-snug",
    ],
    tablet: tw![
        "tablet:text-(length:--slot-key-size,var(--text-sm))",
        "tablet:tracking-snug",
    ],
    laptop: tw![
        "laptop:text-(length:--slot-key-size,var(--text-sm))",
        "laptop:tracking-snug",
    ],
    desktop: tw![
        "desktop:text-(length:--slot-key-size,var(--text-sm))",
        "desktop:tracking-snug",
    ],
    wide_desktop: tw![
        "wide_desktop:text-(length:--slot-key-size,var(--text-sm))",
        "wide_desktop:tracking-snug",
    ],
    widest_desktop: tw![
        "widest_desktop:text-(length:--slot-key-size,var(--text-sm))",
        "widest_desktop:tracking-snug",
    ],
}
