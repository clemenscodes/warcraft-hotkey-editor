use tw_macro::tw;

classes! {
    base: tw![
        "max-w-full",
        "overflow-hidden",
        "whitespace-nowrap",
        "text-ellipsis",
        "font-normal",
        "text-2xl",
        "leading-title",
        "text-(--race-color,var(--color-warcraft-gold))",
        "text-shadow-drop",
    ],
    phone: tw![
        "phone:text-[1.25em]",
        "phone:break-normal",
    ],
    tablet: tw![
        "tablet:text-[1.25em]",
        "tablet:break-normal",
    ],
    laptop: tw![
        "laptop:text-[1.25em]",
        "laptop:break-normal",
    ],
    desktop: tw![
        "desktop:text-[1.25em]",
        "desktop:break-normal",
    ],
    wide_desktop: tw![
        "wide_desktop:text-[1.25em]",
        "wide_desktop:break-normal",
    ],
    widest_desktop: tw![
        "widest_desktop:text-[1.25em]",
        "widest_desktop:break-normal",
    ],
}
