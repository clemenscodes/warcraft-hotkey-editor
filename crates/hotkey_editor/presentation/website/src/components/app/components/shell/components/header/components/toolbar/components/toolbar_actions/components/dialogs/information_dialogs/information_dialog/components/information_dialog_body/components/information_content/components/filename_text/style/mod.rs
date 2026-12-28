use tw_macro::tw;
classes! {
    base: tw![
        "px-8",
        "py-4",
        "rounded-tile",
        "border",
        "border-warcraft-gold/35",
        "bg-warcraft-bg-base/85",
        "text-2xl",
        "text-warcraft-gold",
    ],
    phone: tw![
        "phone:text-sm",
    ],
    tablet: tw![
        "tablet:text-md",
    ],
    laptop: tw![
        "laptop:text-lg",
    ],
    desktop: tw![
        "desktop:text-lg",
    ],
    wide_desktop: tw![
        "wide_desktop:px-11.25",
        "wide_desktop:py-5.5",
        "wide_desktop:text-2xl",
    ],
    widest_desktop: tw![
        "widest_desktop:px-13.5",
        "widest_desktop:py-6.75",
        "widest_desktop:text-3xl",
    ],
}
