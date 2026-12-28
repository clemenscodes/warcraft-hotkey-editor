use tw_macro::tw;

classes! {
    base: tw![
        "@container",
        "flex",
        "items-stretch",
        "flex-none",
        "gap-10",
        "min-h-36",
    ],
    phone: tw![
        "phone:flex-col",
        "phone:min-h-0",
        "phone:gap-2.5",
    ],
    tablet: tw![
        "tablet:flex-col",
        "tablet:min-h-0",
        "tablet:gap-2.5",
    ],
    laptop: tw![
        "laptop:flex-col",
        "laptop:min-h-0",
        "laptop:gap-2.5",
    ],
    desktop: tw![
        "desktop:col-start-2",
        "desktop:row-start-1",
        "desktop:gap-6",
    ],
    wide_desktop: tw![
        "wide_desktop:col-start-2",
        "wide_desktop:row-start-1",
        "wide_desktop:gap-6",
    ],
    widest_desktop: tw![
        "widest_desktop:col-start-2",
        "widest_desktop:row-start-1",
        "widest_desktop:gap-6",
    ],
}
