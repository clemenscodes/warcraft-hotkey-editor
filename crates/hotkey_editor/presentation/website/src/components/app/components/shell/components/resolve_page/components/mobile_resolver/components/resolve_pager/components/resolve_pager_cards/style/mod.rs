use tw_macro::tw;
classes! {
    base: tw![
        "relative",
        "flex",
        "flex-col",
        "shrink-0",
        "h-full",
        "min-w-0",
    ],
    laptop: tw![
        "laptop:grid",
        "laptop:h-auto",
        "laptop:grid-cols-2",
        "laptop:content-start",
        "laptop:gap-x-4",
    ],
    desktop: tw![
        "desktop:grid",
        "desktop:h-auto",
        "desktop:grid-cols-2",
        "desktop:content-start",
        "desktop:gap-x-4",
    ],
    wide_desktop: tw![
        "wide_desktop:grid",
        "wide_desktop:h-auto",
        "wide_desktop:grid-cols-3",
        "wide_desktop:content-start",
        "wide_desktop:gap-x-4",
    ],
    widest_desktop: tw![
        "widest_desktop:grid",
        "widest_desktop:h-auto",
        "widest_desktop:grid-cols-3",
        "widest_desktop:content-start",
        "widest_desktop:gap-x-4",
    ],
}
