use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "items-baseline",
        "justify-center",
        "flex-wrap",
        "gap-3",
        "flex-auto",
    ],
    phone: tw![
        "phone:hidden",
    ],
    tablet: tw![
        "tablet:hidden",
    ],
    laptop: tw![
        "laptop:hidden",
    ],
    desktop: tw![
        "desktop:hidden",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-4.25",
        "wide_desktop:hidden",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-5",
        "widest_desktop:hidden",
    ],
}
