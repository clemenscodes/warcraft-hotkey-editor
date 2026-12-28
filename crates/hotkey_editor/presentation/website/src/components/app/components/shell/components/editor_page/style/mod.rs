use tw_macro::tw;

classes! {
    base: tw![
        "@container",
        "flex",
        "flex-col",
        "gap-2",
        "flex-[1_1_0]",
        "min-h-0",
        "min-w-0",
    ],
    phone: tw![
        "phone:hidden",
    ],
    tablet: tw![
        "tablet:flex-none",
    ],
    laptop: tw![
        "laptop:flex-none",
    ],
    desktop: tw![
        "desktop:grid",
        "desktop:grid-cols-[43rem_minmax(0,1fr)]",
        "desktop:grid-rows-[auto_minmax(0,1fr)]",
        "desktop:gap-x-5",
        "desktop:gap-y-4",
        "desktop:p-4",
    ],
    wide_desktop: tw![
        "wide_desktop:grid",
        "wide_desktop:grid-cols-[64.5rem_minmax(0,1fr)]",
        "wide_desktop:grid-rows-[auto_minmax(0,1fr)]",
        "wide_desktop:gap-x-5",
        "wide_desktop:gap-y-4",
        "wide_desktop:p-4",
    ],
    widest_desktop: tw![
        "widest_desktop:grid",
        "widest_desktop:grid-cols-[86rem_minmax(0,1fr)]",
        "widest_desktop:grid-rows-[auto_minmax(0,1fr)]",
        "widest_desktop:gap-x-5",
        "widest_desktop:gap-y-4",
        "widest_desktop:p-4",
    ],
}
