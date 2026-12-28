use tw_macro::tw;

classes! {
    base: tw![
        "relative",
        "flex-1",
        "min-h-0",
        "flex",
        "flex-col",
        "gap-4",
        "pt-6",
        "px-6",
        "pb-6",
    ],
    phone: tw![
        "phone:gap-3",
        "phone:pt-4",
        "phone:px-4",
        "phone:pb-4",
    ],
    tablet: tw![
        "tablet:gap-3",
        "tablet:pt-4",
        "tablet:px-4",
        "tablet:pb-4",
    ],
    laptop: tw![
        "laptop:gap-3",
        "laptop:pt-4",
        "laptop:px-4",
        "laptop:pb-4",
    ],
    desktop: tw![
        "desktop:gap-3.5",
        "desktop:p-0",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-5.25",
        "wide_desktop:p-0",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-5.5",
        "widest_desktop:p-0",
    ],
}
