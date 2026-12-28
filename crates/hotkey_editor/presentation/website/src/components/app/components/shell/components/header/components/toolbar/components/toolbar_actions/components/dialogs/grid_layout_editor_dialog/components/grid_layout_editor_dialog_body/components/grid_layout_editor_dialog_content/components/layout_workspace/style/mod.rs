use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "flex-col",
        "items-center",
        "gap-16",
    ],
    phone: tw![
        "phone:flex-1",
        "phone:justify-center-safe",
        "phone:w-full",
        "phone:gap-5",
    ],
    tablet: tw![
        "tablet:justify-start",
        "tablet:w-[40dvh]",
        "tablet:gap-5",
    ],
    laptop: tw![
        "laptop:justify-start",
        "laptop:w-[40dvh]",
        "laptop:gap-5",
    ],
    desktop: tw![
        "desktop:justify-start",
        "desktop:w-[40dvh]",
        "desktop:gap-5",
    ],
    wide_desktop: tw![
        "wide_desktop:justify-start",
        "wide_desktop:w-[40dvh]",
        "wide_desktop:gap-7",
    ],
    widest_desktop: tw![
        "widest_desktop:justify-start",
        "widest_desktop:w-[40dvh]",
        "widest_desktop:gap-8.5",
    ],
}
