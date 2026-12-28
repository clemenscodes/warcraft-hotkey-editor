use tw_macro::tw;
classes! {
    base: tw![
        "block",
        "h-[2.4rem]",
        "w-auto",
        "flex-none",
        "filter-[drop-shadow(0_1px_0_color-mix(in_oklab,var(--color-warcraft-shadow)_70%,transparent))]",
    ],
    phone: tw![
        "phone:w-8",
        "phone:h-auto",
    ],
    tablet: tw![
        "tablet:w-8",
        "tablet:h-auto",
    ],
    laptop: tw![
        "laptop:w-8",
        "laptop:h-auto",
    ],
    desktop: tw![
        "desktop:w-8",
        "desktop:h-auto",
    ],
    wide_desktop: tw![
        "wide_desktop:w-11.25",
        "wide_desktop:h-auto",
    ],
    widest_desktop: tw![
        "widest_desktop:w-13.5",
        "widest_desktop:h-auto",
    ],
}
