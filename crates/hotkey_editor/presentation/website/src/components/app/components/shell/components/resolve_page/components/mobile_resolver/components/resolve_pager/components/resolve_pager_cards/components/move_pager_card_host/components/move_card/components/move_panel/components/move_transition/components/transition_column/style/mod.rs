use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "flex-[1_1_0]",
        "justify-center",
        "min-w-0",
    ],
    phone: tw![
        "phone:flex-none",
        "phone:w-[15em]",
        "phone:max-w-full",
    ],
    tablet: tw![
        "tablet:flex-none",
        "tablet:w-[38%]",
    ],
    laptop: tw![
        "laptop:flex-none",
        "laptop:w-[38%]",
    ],
    desktop: tw![
        "desktop:flex-none",
        "desktop:w-[38%]",
    ],
    wide_desktop: tw![
        "wide_desktop:flex-none",
        "wide_desktop:w-[38%]",
    ],
    widest_desktop: tw![
        "widest_desktop:flex-none",
        "widest_desktop:w-[38%]",
    ],
}
