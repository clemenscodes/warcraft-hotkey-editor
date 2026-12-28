use tw_macro::tw;

classes! {
    base: tw![
        "flex",
        "flex-col",
        "gap-2",
    ],
    phone: tw![
        "phone:gap-1.5",
    ],
    tablet: tw![
        "tablet:grid",
        "tablet:grid-cols-2",
        "tablet:content-start",
        "tablet:gap-1.5",
    ],
    laptop: tw![
        "laptop:grid",
        "laptop:grid-cols-3",
        "laptop:content-start",
        "laptop:gap-1.5",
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
