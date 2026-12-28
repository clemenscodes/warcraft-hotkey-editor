use tw_macro::tw;

classes! {
    base: tw![
        "text-center",
        "max-w-360",
        "uppercase",
        "tracking-heading",
        "leading-heading",
        "text-(--race-color,var(--color-warcraft-gold))/85",
        "text-shadow-drop",
    ],
    phone: tw![
        "phone:normal-case",
        "phone:text-sm",
        "phone:tracking-normal",
    ],
    tablet: tw![
        "tablet:text-md",
    ],
    laptop: tw![
        "laptop:text-md",
    ],
    desktop: tw![
        "desktop:text-md",
    ],
    wide_desktop: tw![
        "wide_desktop:text-xl",
    ],
    widest_desktop: tw![
        "widest_desktop:text-2xl",
    ],
}
