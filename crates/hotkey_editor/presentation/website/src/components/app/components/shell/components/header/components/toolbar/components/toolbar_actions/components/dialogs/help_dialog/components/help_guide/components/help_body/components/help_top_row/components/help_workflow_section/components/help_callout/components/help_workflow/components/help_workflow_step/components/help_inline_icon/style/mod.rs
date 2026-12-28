use tw_macro::tw;
classes! {
    base: tw![
        "inline-flex",
        "items-center",
        "justify-center",
        "size-[1.7em]",
        "align-[-0.3em]",
        "text-warcraft-gold",
        "[&_svg]:w-full",
        "[&_svg]:h-full",
    ],
    phone: tw![
        "phone:size-[1.15em]",
        "phone:align-[-0.2em]",
    ],
    tablet: tw![
        "tablet:size-[1.15em]",
        "tablet:align-[-0.2em]",
    ],
    laptop: tw![
        "laptop:size-[1.15em]",
        "laptop:align-[-0.2em]",
    ],
    desktop: tw![
        "desktop:size-[1.15em]",
        "desktop:align-[-0.2em]",
    ],
    wide_desktop: tw![
        "wide_desktop:size-[1.15em]",
        "wide_desktop:align-[-0.2em]",
    ],
    widest_desktop: tw![
        "widest_desktop:size-[1.15em]",
        "widest_desktop:align-[-0.2em]",
    ],
}
