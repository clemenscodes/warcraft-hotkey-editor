use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "relative",
        "flex",
        "items-center",
        "justify-center",
        "gap-[2.69cqi]",
        "w-full",
    ],
    phone: tw![
        "phone:flex-1",
        "phone:flex-col",
        "phone:justify-center",
        "phone:gap-[1em]",
    ],
    tablet: tw![
        "tablet:justify-between",
    ],
    laptop: tw![
        "laptop:justify-between",
    ],
    desktop: tw![
        "desktop:justify-between",
    ],
    wide_desktop: tw![
        "wide_desktop:justify-between",
    ],
    widest_desktop: tw![
        "widest_desktop:justify-between",
    ],
}
