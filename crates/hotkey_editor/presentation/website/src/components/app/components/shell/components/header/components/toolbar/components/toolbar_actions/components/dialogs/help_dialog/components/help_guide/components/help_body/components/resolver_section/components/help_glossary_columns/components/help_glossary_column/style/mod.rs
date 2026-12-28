use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "flex",
        "flex-col",
        "gap-6",
        "flex-1",
        "min-w-0",
    ],
    phone: tw![
        "phone:grid",
        "phone:grid-cols-1",
        "phone:gap-x-[2em]",
        "phone:gap-y-[1em]",
        "phone:content-start",
    ],
    tablet: tw![
        "tablet:grid",
        "tablet:grid-cols-2",
        "tablet:gap-x-[2em]",
        "tablet:gap-y-[1em]",
        "tablet:content-start",
    ],
    laptop: tw![
        "laptop:grid",
        "laptop:grid-cols-2",
        "laptop:gap-x-[2em]",
        "laptop:gap-y-[1em]",
        "laptop:content-start",
    ],
    desktop: tw![
        "desktop:grid",
        "desktop:grid-cols-2",
        "desktop:gap-x-[2em]",
        "desktop:gap-y-[1em]",
        "desktop:content-start",
    ],
    wide_desktop: tw![
        "wide_desktop:grid",
        "wide_desktop:grid-cols-2",
        "wide_desktop:gap-x-[2em]",
        "wide_desktop:gap-y-[1em]",
        "wide_desktop:content-start",
    ],
    widest_desktop: tw![
        "widest_desktop:grid",
        "widest_desktop:grid-cols-2",
        "widest_desktop:gap-x-[2em]",
        "widest_desktop:gap-y-[1em]",
        "widest_desktop:content-start",
    ],
}
