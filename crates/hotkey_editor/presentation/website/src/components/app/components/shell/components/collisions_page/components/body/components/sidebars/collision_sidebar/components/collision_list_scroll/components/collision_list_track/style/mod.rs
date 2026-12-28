use tw_macro::tw;

classes! {
    base: tw![
        "flex",
        "flex-col",
        "gap-2",
    ],
    phone: tw![
        "phone:flex-row",
        "phone:flex-nowrap",
        "phone:w-max",
        "phone:min-w-full",
        "phone:items-stretch",
        "phone:h-full",
        "phone:px-1.5",
        "phone:py-0",
    ],
    tablet: tw![
        "tablet:flex-row",
        "tablet:flex-nowrap",
        "tablet:w-max",
        "tablet:min-w-full",
        "tablet:items-stretch",
        "tablet:h-full",
        "tablet:px-1.5",
        "tablet:py-0",
    ],
    laptop: tw![
        "laptop:flex-row",
        "laptop:flex-nowrap",
        "laptop:w-max",
        "laptop:min-w-full",
        "laptop:items-stretch",
        "laptop:h-full",
        "laptop:px-1.5",
        "laptop:py-0",
    ],
    desktop: tw![
        "desktop:grid",
        "desktop:grid-cols-2",
        "desktop:content-start",
    ],
    wide_desktop: tw![
        "wide_desktop:grid",
        "wide_desktop:grid-cols-3",
        "wide_desktop:content-start",
    ],
    widest_desktop: tw![
        "widest_desktop:grid",
        "widest_desktop:grid-cols-4",
        "widest_desktop:content-start",
    ],
}
