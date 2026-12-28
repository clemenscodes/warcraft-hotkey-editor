use tw_macro::tw;

classes! {
    base: tw![
        "flex",
        "flex-col",
        "items-center",
        "gap-3",
        "pt-2",
        "flex-[1_1_0]",
        "min-w-0",
        "self-stretch",
        "@container",
        "max-w-144.5",
    ],
    phone: tw![
        "phone:max-w-120.5",
    ],
    tablet: tw![
        "tablet:max-w-132.5",
    ],
    laptop: tw![
        "laptop:max-w-132.5",
    ],
    desktop: tw![
        "desktop:max-w-132.5",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-4.25",
        "wide_desktop:pt-2.75",
        "wide_desktop:max-w-185.5",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-5",
        "widest_desktop:pt-3.5",
        "widest_desktop:max-w-225.25",
    ],
}
