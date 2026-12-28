use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "list-none",
        "p-0",
        "w-full",
        "max-w-440",
        "self-center",
        "flex",
        "flex-col",
    ],
    phone: tw![
        "phone:max-w-full",
        "phone:px-3",
        "phone:touch-pan-y",
    ],
    tablet: tw![
        "tablet:max-w-full",
        "tablet:touch-pan-y",
    ],
    laptop: tw![
        "laptop:max-w-full",
        "laptop:touch-pan-y",
    ],
    desktop: tw![
        "desktop:max-w-full",
        "desktop:touch-pan-y",
    ],
    wide_desktop: tw![
        "wide_desktop:max-w-full",
        "wide_desktop:touch-pan-y",
    ],
    widest_desktop: tw![
        "widest_desktop:max-w-full",
        "widest_desktop:touch-pan-y",
    ],
}
