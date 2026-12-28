use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "items-center",
        "justify-between",
        "gap-8",
        "px-8",
        "py-5",
        "border-t",
        "border-warcraft-gold/14",
        "last:border-b",
        "last:border-warcraft-gold/14",
    ],
    phone: tw![
        "phone:gap-3",
        "phone:px-2",
        "phone:py-3",
        "phone:touch-pan-y",
    ],
    tablet: tw![
        "tablet:gap-3",
        "tablet:px-2",
        "tablet:py-3",
        "tablet:touch-pan-y",
    ],
    laptop: tw![
        "laptop:gap-3",
        "laptop:px-2",
        "laptop:py-3",
        "laptop:touch-pan-y",
    ],
    desktop: tw![
        "desktop:gap-3",
        "desktop:px-2",
        "desktop:py-3",
        "desktop:touch-pan-y",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-4.25",
        "wide_desktop:px-2.75",
        "wide_desktop:py-4.25",
        "wide_desktop:touch-pan-y",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-5",
        "widest_desktop:px-3.5",
        "widest_desktop:py-5",
        "widest_desktop:touch-pan-y",
    ],
}
