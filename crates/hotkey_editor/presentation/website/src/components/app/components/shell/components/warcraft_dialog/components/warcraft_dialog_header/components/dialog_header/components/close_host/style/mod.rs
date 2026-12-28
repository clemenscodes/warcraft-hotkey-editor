use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "absolute",
        "right-4",
        "top-1/2",
        "-translate-y-1/2",
        "w-10",
        "h-10",
    ],
    phone: tw![
        "phone:right-2",
    ],
    tablet: tw![
        "tablet:right-2",
    ],
    laptop: tw![
        "laptop:right-2",
    ],
    desktop: tw![
        "desktop:right-2",
    ],
    wide_desktop: tw![
        "wide_desktop:w-14",
        "wide_desktop:h-14",
        "wide_desktop:right-2.75",
    ],
    widest_desktop: tw![
        "widest_desktop:w-17",
        "widest_desktop:h-17",
        "widest_desktop:right-3.5",
    ],
}
