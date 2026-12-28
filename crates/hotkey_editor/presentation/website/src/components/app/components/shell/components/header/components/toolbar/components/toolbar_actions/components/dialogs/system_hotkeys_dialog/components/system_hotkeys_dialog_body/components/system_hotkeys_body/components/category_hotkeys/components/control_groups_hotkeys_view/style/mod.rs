use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "flex",
        "flex-col",
        "items-center",
        "gap-8",
        "w-full",
    ],
    phone: tw![
        "phone:gap-3.5",
        "phone:px-3",
    ],
    tablet: tw![
        "tablet:gap-3.5",
    ],
    laptop: tw![
        "laptop:gap-3.5",
    ],
    desktop: tw![
        "desktop:gap-3.5",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-5",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-6",
    ],
}
