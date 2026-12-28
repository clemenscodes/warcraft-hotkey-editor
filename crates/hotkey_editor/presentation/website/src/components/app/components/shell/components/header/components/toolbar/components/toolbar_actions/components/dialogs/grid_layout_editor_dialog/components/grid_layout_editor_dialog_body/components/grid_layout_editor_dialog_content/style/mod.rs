use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "flex-col",
        "items-center",
        "justify-center",
        "gap-16",
    ],
    phone: tw![
        "phone:flex-1",
        "phone:justify-start",
        "phone:gap-5",
    ],
    tablet: tw![
        "tablet:flex-1",
        "tablet:justify-center-safe",
        "tablet:gap-5",
    ],
    laptop: tw![
        "laptop:flex-1",
        "laptop:justify-center-safe",
        "laptop:gap-5",
    ],
    desktop: tw![
        "desktop:flex-1",
        "desktop:justify-center-safe",
        "desktop:gap-5",
    ],
    wide_desktop: tw![
        "wide_desktop:flex-1",
        "wide_desktop:justify-center-safe",
        "wide_desktop:gap-7",
    ],
    widest_desktop: tw![
        "widest_desktop:flex-1",
        "widest_desktop:justify-center-safe",
        "widest_desktop:gap-8.5",
    ],
}
