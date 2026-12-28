use tw_macro::tw;
classes! {
    base: tw![
        "grid",
        "grid-cols-[34rem_minmax(0,1fr)]",
        "gap-10",
        "items-stretch",
        "flex-[1_1_0]",
        "min-h-0",
    ],
    phone: tw![
        "phone:grid-cols-[1fr]",
        "phone:flex-none",
        "phone:min-h-auto",
    ],
    tablet: tw![
        "tablet:grid-cols-[1fr]",
        "tablet:flex-none",
        "tablet:min-h-auto",
    ],
    laptop: tw![
        "laptop:grid-cols-[1fr]",
        "laptop:flex-none",
        "laptop:min-h-auto",
    ],
    desktop: tw![
        "desktop:contents",
        "desktop:*:first:col-start-1",
        "desktop:*:first:row-start-1",
        "desktop:*:first:row-span-2",
        "desktop:*:last:col-start-2",
        "desktop:*:last:row-start-2",
    ],
    wide_desktop: tw![
        "wide_desktop:contents",
        "wide_desktop:*:first:col-start-1",
        "wide_desktop:*:first:row-start-1",
        "wide_desktop:*:first:row-span-2",
        "wide_desktop:*:last:col-start-2",
        "wide_desktop:*:last:row-start-2",
    ],
    widest_desktop: tw![
        "widest_desktop:contents",
        "widest_desktop:*:first:col-start-1",
        "widest_desktop:*:first:row-start-1",
        "widest_desktop:*:first:row-span-2",
        "widest_desktop:*:last:col-start-2",
        "widest_desktop:*:last:row-start-2",
    ],
}
