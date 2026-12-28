use tw_macro::tw;

classes! {
    base: tw![
        "grid",
        "grid-cols-[minmax(0,1fr)_auto_auto]",
        "items-stretch",
        "gap-x-3.5",
        "h-20",
    ],
    phone: tw![
        "phone:h-[3.4em]",
        "phone:gap-x-[0.6em]",
    ],
    tablet: tw![
        "tablet:h-[3.4em]",
        "tablet:gap-x-[0.6em]",
    ],
    laptop: tw![
        "laptop:h-[3.4em]",
        "laptop:gap-x-[0.6em]",
    ],
    desktop: tw![
        "desktop:h-[3.4em]",
        "desktop:gap-x-[0.6em]",
    ],
    wide_desktop: tw![
        "wide_desktop:h-[3.4em]",
        "wide_desktop:gap-x-[0.6em]",
    ],
    widest_desktop: tw![
        "widest_desktop:h-[3.4em]",
        "widest_desktop:gap-x-[0.6em]",
    ],
}
