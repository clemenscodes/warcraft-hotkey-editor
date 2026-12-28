use tw_macro::tw;

classes! {
    base: tw![
        "@container",
        "flex-1",
        "min-h-0",
        "flex",
        "flex-col",
        "items-center",
        "gap-6",
        "overflow-y-auto",
        "pt-10",
        "px-12",
        "pb-10",
    ],
    phone: tw![
        "phone:justify-start",
        "phone:gap-5",
        "phone:pt-5",
        "phone:px-4",
        "phone:pb-6",
    ],
    tablet: tw![
        "tablet:justify-center-safe",
        "tablet:gap-5",
        "tablet:pt-5",
        "tablet:px-4",
        "tablet:pb-6",
    ],
    laptop: tw![
        "laptop:justify-center-safe",
        "laptop:gap-5",
        "laptop:pt-5",
        "laptop:px-4",
        "laptop:pb-6",
    ],
    desktop: tw![
        "desktop:justify-center-safe",
        "desktop:gap-5",
        "desktop:pt-5",
        "desktop:px-4",
        "desktop:pb-6",
    ],
    wide_desktop: tw![
        "wide_desktop:justify-center-safe",
        "wide_desktop:gap-7",
        "wide_desktop:pt-7",
        "wide_desktop:px-5.5",
        "wide_desktop:pb-8.5",
    ],
    widest_desktop: tw![
        "widest_desktop:justify-center-safe",
        "widest_desktop:gap-8.5",
        "widest_desktop:pt-8.5",
        "widest_desktop:px-6.75",
        "widest_desktop:pb-10.25",
    ],
}
