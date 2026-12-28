use tw_macro::tw;

classes! {
    base: tw![
        "@container",
        "flex",
        "flex-col",
        "justify-center",
        "min-w-0",
        "shrink-0",
        "py-1.5",
    ],
    tablet: tw![
        "tablet:min-h-0",
        "tablet:w-full",
    ],
    laptop: tw![
        "laptop:min-h-0",
        "laptop:w-full",
    ],
    desktop: tw![
        "desktop:min-h-0",
        "desktop:w-full",
    ],
    wide_desktop: tw![
        "wide_desktop:min-h-0",
        "wide_desktop:w-full",
    ],
    widest_desktop: tw![
        "widest_desktop:min-h-0",
        "widest_desktop:w-full",
    ],
}
