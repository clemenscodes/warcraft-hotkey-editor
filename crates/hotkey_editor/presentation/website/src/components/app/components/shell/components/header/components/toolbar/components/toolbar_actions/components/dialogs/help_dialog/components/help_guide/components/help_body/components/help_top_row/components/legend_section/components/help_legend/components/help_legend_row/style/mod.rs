use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "items-center",
        "gap-5",
    ],
    phone: tw![
        "phone:gap-[0.8em]",
    ],
    tablet: tw![
        "tablet:gap-[0.8em]",
        "tablet:whitespace-nowrap",
    ],
    laptop: tw![
        "laptop:gap-[0.8em]",
        "laptop:whitespace-nowrap",
    ],
    desktop: tw![
        "desktop:gap-[0.8em]",
        "desktop:whitespace-nowrap",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-[0.8em]",
        "wide_desktop:whitespace-nowrap",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-[0.8em]",
        "widest_desktop:whitespace-nowrap",
    ],
}
