use tw_macro::tw;
classes! {
    base: tw![
        "inline-flex",
        "[&_svg]:size-[1em]",
        "absolute",
        "left-[50%]",
        "top-[50%]",
        "transform-[translate(-50%,-50%)]",
        "flex-none",
        "text-warcraft-gold",
        "text-3xl",
        "leading-none",
        "text-shadow-drop",
    ],
    phone: tw![
        "phone:static",
        "phone:transform-[rotate(90deg)]",
        "phone:text-[2em]",
    ],
    tablet: tw![
        "tablet:text-[2.5em]",
    ],
    laptop: tw![
        "laptop:text-[2.5em]",
    ],
    desktop: tw![
        "desktop:text-[2.5em]",
    ],
    wide_desktop: tw![
        "wide_desktop:text-[2.5em]",
    ],
    widest_desktop: tw![
        "widest_desktop:text-[2.5em]",
    ],
}
