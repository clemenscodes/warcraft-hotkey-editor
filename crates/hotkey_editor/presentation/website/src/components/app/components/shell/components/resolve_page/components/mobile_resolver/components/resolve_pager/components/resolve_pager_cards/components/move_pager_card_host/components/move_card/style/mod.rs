use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "grid",
    ],
    phone: tw![
        "phone:flex-1",
        "phone:min-h-0",
        "phone:text-[4.47cqi]",
    ],
    tablet: tw![
        "tablet:text-[1.65cqi]",
    ],
    laptop: tw![
        "laptop:text-[1.65cqi]",
        "laptop:flex-1",
    ],
    desktop: tw![
        "desktop:text-[1.65cqi]",
        "desktop:flex-1",
    ],
    wide_desktop: tw![
        "wide_desktop:text-[1.65cqi]",
        "wide_desktop:flex-1",
    ],
    widest_desktop: tw![
        "widest_desktop:text-[1.65cqi]",
        "widest_desktop:flex-1",
    ],
}
