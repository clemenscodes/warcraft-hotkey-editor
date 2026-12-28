use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "grid",
        "grid-cols-2",
        "gap-9",
        "w-full",
    ],
    phone: tw![
        "phone:grid-cols-1",
        "phone:gap-2.5",
    ],
    tablet: tw![
        "tablet:grid-cols-1",
        "tablet:gap-2.5",
    ],
    laptop: tw![
        "laptop:grid-cols-1",
        "laptop:gap-2.5",
    ],
    desktop: tw![
        "desktop:grid-cols-2",
        "desktop:gap-2.5",
    ],
    wide_desktop: tw![
        "wide_desktop:grid-cols-2",
        "wide_desktop:gap-3.5",
    ],
    widest_desktop: tw![
        "widest_desktop:grid-cols-2",
        "widest_desktop:gap-4.25",
    ],
}
