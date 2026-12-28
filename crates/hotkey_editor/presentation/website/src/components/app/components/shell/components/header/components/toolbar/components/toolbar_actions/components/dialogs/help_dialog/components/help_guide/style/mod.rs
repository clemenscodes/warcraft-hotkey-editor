use tw_macro::tw;

classes! {
    base: tw![
        "@container",
        "flex-1",
        "min-h-0",
        "flex",
        "flex-col",
        "gap-6",
        "pt-10",
        "px-12",
        "pb-10",
        "overflow-y-auto",
    ],
    phone: tw![
        "phone:pt-6",
        "phone:px-8",
        "phone:pb-6",
    ],
    tablet: tw![
        "tablet:pt-6",
        "tablet:px-8",
        "tablet:pb-6",
    ],
    laptop: tw![
        "laptop:pt-6",
        "laptop:px-8",
        "laptop:pb-6",
    ],
    desktop: tw![
        "desktop:pt-6",
        "desktop:px-8",
        "desktop:pb-6",
    ],
    wide_desktop: tw![
        "wide_desktop:pt-8.5",
        "wide_desktop:px-11.25",
        "wide_desktop:pb-8.5",
    ],
    widest_desktop: tw![
        "widest_desktop:pt-10.25",
        "widest_desktop:px-13.5",
        "widest_desktop:pb-10.25",
    ],
}
