use tw_macro::tw;
classes! {
    base: tw![
        "inline-flex",
        "[&_svg]:size-[1em]",
        "rotate-180",
    ],
    phone: tw![
        "phone:flex-none",
        "phone:text-[0.9em]",
        "phone:leading-none",
        "phone:transition-[transform]",
        "phone:duration-slow",
    ],
    tablet: tw![
        "tablet:flex-none",
        "tablet:text-[0.9em]",
        "tablet:leading-none",
        "tablet:transition-[transform]",
        "tablet:duration-slow",
    ],
    laptop: tw![
        "laptop:flex-none",
        "laptop:text-[0.9em]",
        "laptop:leading-none",
        "laptop:transition-[transform]",
        "laptop:duration-slow",
    ],
    desktop: tw![
        "desktop:flex-none",
        "desktop:text-[0.9em]",
        "desktop:leading-none",
        "desktop:transition-[transform]",
        "desktop:duration-slow",
    ],
    wide_desktop: tw![
        "wide_desktop:flex-none",
        "wide_desktop:text-[0.9em]",
        "wide_desktop:leading-none",
        "wide_desktop:transition-[transform]",
        "wide_desktop:duration-slow",
    ],
    widest_desktop: tw![
        "widest_desktop:flex-none",
        "widest_desktop:text-[0.9em]",
        "widest_desktop:leading-none",
        "widest_desktop:transition-[transform]",
        "widest_desktop:duration-slow",
    ],
}
