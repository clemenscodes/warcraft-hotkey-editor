use tw_macro::tw;

classes! {
    base: tw![
        "relative",
        "flex",
        "items-center",
        "justify-center",
        "gap-6",
        "w-full",
    ],
    phone: tw![
        "phone:gap-[1.5em]",
    ],
    tablet: tw![
        "tablet:gap-[1.5em]",
    ],
    laptop: tw![
        "laptop:gap-[1.5em]",
    ],
    desktop: tw![
        "desktop:gap-[1.5em]",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-[1.5em]",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-[1.5em]",
    ],
}
