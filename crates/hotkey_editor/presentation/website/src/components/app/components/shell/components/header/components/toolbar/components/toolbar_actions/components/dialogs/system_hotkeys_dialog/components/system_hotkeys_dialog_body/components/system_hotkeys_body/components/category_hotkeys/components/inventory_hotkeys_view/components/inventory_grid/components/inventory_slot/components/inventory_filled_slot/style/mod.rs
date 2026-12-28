use tw_macro::tw;

classes! {
    base: tw![
        "relative",
        "group/tooltip",
        "[anchor-name:--tooltip-anchor]",
        "[anchor-scope:--tooltip-anchor]",
        "cursor-pointer",
        "touch-none",
        "focus:outline-none",
        "kb-focus:outline-none",
    ],
    phone: tw![
        "phone:aspect-[1/0.85]",
        "phone:min-h-0",
    ],
    tablet: tw![
        "tablet:aspect-[1/0.85]",
        "tablet:min-h-0",
    ],
    laptop: tw![
        "laptop:aspect-[1/0.85]",
        "laptop:min-h-0",
    ],
    desktop: tw![
        "desktop:aspect-[1/0.85]",
        "desktop:min-h-0",
    ],
    wide_desktop: tw![
        "wide_desktop:aspect-[1/0.85]",
        "wide_desktop:min-h-0",
    ],
    widest_desktop: tw![
        "widest_desktop:aspect-[1/0.85]",
        "widest_desktop:min-h-0",
    ],
}
