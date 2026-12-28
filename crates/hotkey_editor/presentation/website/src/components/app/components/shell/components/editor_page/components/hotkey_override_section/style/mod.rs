use tw_macro::tw;

classes! {
    base: tw![
        "flex",
        "flex-col",
        "min-w-0",
        "self-start",
    ],
    phone: tw![
        "phone:w-full",
        "phone:self-stretch",
        "phone:items-center",
        "phone:*:first:pb-[2cqi]",
    ],
    tablet: tw![
        "tablet:w-full",
        "tablet:self-stretch",
        "tablet:items-center",
        "tablet:*:first:pb-[1cqi]",
    ],
    laptop: tw![
        "laptop:w-full",
        "laptop:self-stretch",
        "laptop:items-center",
        "laptop:*:first:pb-[1cqi]",
    ],
    desktop: tw![
        "desktop:w-full",
        "desktop:self-stretch",
        "desktop:items-center",
        "desktop:*:first:pb-[1cqi]",
    ],
    wide_desktop: tw![
        "wide_desktop:w-full",
        "wide_desktop:self-stretch",
        "wide_desktop:items-center",
        "wide_desktop:*:first:pb-[1cqi]",
    ],
    widest_desktop: tw![
        "widest_desktop:w-full",
        "widest_desktop:self-stretch",
        "widest_desktop:items-center",
        "widest_desktop:*:first:pb-[1cqi]",
    ],
}
