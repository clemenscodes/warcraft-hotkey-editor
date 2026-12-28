use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "relative",
        "flex",
        "items-center",
        "justify-center",
        "gap-6",
        "flex-none",
        "pt-6",
        "px-18",
        "pb-6",
        "border-b",
        "border-warcraft-gold/40",
    ],
    phone: tw![
        "phone:gap-2",
        "phone:min-h-10",
        "phone:px-14",
        "phone:py-3",
    ],
    tablet: tw![
        "tablet:gap-2",
        "tablet:min-h-10",
        "tablet:px-14",
        "tablet:py-3",
    ],
    laptop: tw![
        "laptop:gap-2",
        "laptop:min-h-10",
        "laptop:px-14",
        "laptop:py-3",
    ],
    desktop: tw![
        "desktop:gap-2",
        "desktop:min-h-10",
        "desktop:px-14",
        "desktop:py-3",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-2.75",
        "wide_desktop:min-h-14",
        "wide_desktop:px-19.5",
        "wide_desktop:py-4.25",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-3.5",
        "widest_desktop:min-h-17",
        "widest_desktop:px-23.75",
        "widest_desktop:py-5",
    ],
}
