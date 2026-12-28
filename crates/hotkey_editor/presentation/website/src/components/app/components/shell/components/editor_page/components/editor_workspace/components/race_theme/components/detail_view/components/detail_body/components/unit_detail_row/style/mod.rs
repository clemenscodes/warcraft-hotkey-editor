use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "flex",
        "flex-col",
        "items-stretch",
        "px-0",
        "pt-0",
        "flex-none",
        "min-h-0",
        "gap-5",
    ],
    phone: tw![
        "phone:grid",
        "phone:grid-cols-[minmax(0,1fr)]",
        "phone:gap-6",
        "phone:items-start",
    ],
    tablet: tw![
        "tablet:grid",
        "tablet:grid-cols-[minmax(0,1fr)]",
        "tablet:gap-6",
        "tablet:items-start",
    ],
    laptop: tw![
        "laptop:grid",
        "laptop:grid-cols-[minmax(0,1fr)]",
        "laptop:gap-6",
        "laptop:items-start",
    ],
    desktop: tw![
        "desktop:grid",
        "desktop:grid-cols-[minmax(0,1fr)]",
        "desktop:grid-rows-[minmax(0,1fr)_auto]",
        "desktop:flex-[1_1_0]",
        "desktop:*:first:size-full",
    ],
    wide_desktop: tw![
        "wide_desktop:grid",
        "wide_desktop:grid-cols-[minmax(0,1fr)]",
        "wide_desktop:grid-rows-[minmax(0,1fr)_auto]",
        "wide_desktop:flex-[1_1_0]",
        "wide_desktop:*:first:size-full",
    ],
    widest_desktop: tw![
        "widest_desktop:grid",
        "widest_desktop:grid-cols-[minmax(0,1fr)]",
        "widest_desktop:grid-rows-[minmax(0,1fr)_auto]",
        "widest_desktop:flex-[1_1_0]",
        "widest_desktop:*:first:size-full",
    ],
}
