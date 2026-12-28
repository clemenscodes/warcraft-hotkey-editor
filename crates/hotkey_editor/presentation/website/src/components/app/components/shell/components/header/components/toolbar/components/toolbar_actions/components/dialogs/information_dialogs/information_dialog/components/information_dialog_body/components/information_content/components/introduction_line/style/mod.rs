use tw_macro::tw;
classes! {
    base: tw![
        "max-w-360",
        "text-center",
        "uppercase",
        "tracking-heading",
        "text-2xl",
        "leading-body",
        "text-warcraft-gold/75",
        "text-shadow-drop",
    ],
    phone: tw![
        "phone:text-sm",
        "phone:normal-case",
        "phone:tracking-normal",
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
        "wide_desktop:max-w-504",
        "wide_desktop:text-2xl",
    ],
    widest_desktop: tw![
        "widest_desktop:max-w-612",
        "widest_desktop:text-3xl",
    ],
}
