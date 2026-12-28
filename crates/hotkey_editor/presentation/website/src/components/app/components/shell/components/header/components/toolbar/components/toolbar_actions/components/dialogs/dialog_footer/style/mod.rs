use tw_macro::tw;

classes! {
    base: tw![
        "flex",
        "items-center",
        "justify-end",
        "flex-none",
        "gap-4",
        "pt-6",
        "px-18",
        "pb-7",
        "border-t",
        "border-warcraft-gold/40",
    ],
    phone: tw![
        "phone:justify-center",
        "phone:px-6",
    ],
    tablet: tw![
        "tablet:justify-center",
        "tablet:px-6",
    ],
    laptop: tw![
        "laptop:justify-center",
        "laptop:px-6",
    ],
    desktop: tw![
        "desktop:justify-center",
        "desktop:px-6",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-5.5",
        "wide_desktop:pt-8.5",
        "wide_desktop:pb-9.75",
        "wide_desktop:justify-center",
        "wide_desktop:px-8.5",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-6.75",
        "widest_desktop:pt-10.25",
        "widest_desktop:pb-12",
        "widest_desktop:justify-center",
        "widest_desktop:px-10.25",
    ],
}
