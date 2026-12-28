use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "flex-col",
        "w-full",
    ],
    phone: tw![
        "phone:flex-1",
        "phone:justify-center-safe",
    ],
    tablet: tw![
        "tablet:flex-1",
        "tablet:justify-center-safe",
        "tablet:p-6",
    ],
    laptop: tw![
        "laptop:flex-1",
        "laptop:justify-center-safe",
        "laptop:p-6",
    ],
    desktop: tw![
        "desktop:flex-1",
        "desktop:justify-center-safe",
        "desktop:pt-5",
        "desktop:px-4",
        "desktop:pb-6",
    ],
    wide_desktop: tw![
        "wide_desktop:flex-1",
        "wide_desktop:justify-center-safe",
        "wide_desktop:pt-7",
        "wide_desktop:px-5.5",
        "wide_desktop:pb-8.5",
    ],
    widest_desktop: tw![
        "widest_desktop:flex-1",
        "widest_desktop:justify-center-safe",
        "widest_desktop:pt-8.5",
        "widest_desktop:px-6.75",
        "widest_desktop:pb-10.25",
    ],
}
