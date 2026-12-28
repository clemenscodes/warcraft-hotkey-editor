use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "grid",
        "grid-cols-[repeat(4,9rem)]",
        "auto-rows-36",
        "gap-5",
    ],
    phone: tw![
        "phone:w-full",
        "phone:grid-cols-4",
        "phone:auto-rows-auto",
        "phone:gap-2",
    ],
    tablet: tw![
        "tablet:w-full",
        "tablet:grid-cols-4",
        "tablet:auto-rows-auto",
        "tablet:gap-2",
    ],
    laptop: tw![
        "laptop:w-full",
        "laptop:grid-cols-4",
        "laptop:auto-rows-auto",
        "laptop:gap-2",
    ],
    desktop: tw![
        "desktop:w-full",
        "desktop:grid-cols-4",
        "desktop:auto-rows-auto",
        "desktop:gap-2",
    ],
    wide_desktop: tw![
        "wide_desktop:w-full",
        "wide_desktop:grid-cols-4",
        "wide_desktop:auto-rows-auto",
        "wide_desktop:gap-2.75",
    ],
    widest_desktop: tw![
        "widest_desktop:w-full",
        "widest_desktop:grid-cols-4",
        "widest_desktop:auto-rows-auto",
        "widest_desktop:gap-3.5",
    ],
}
