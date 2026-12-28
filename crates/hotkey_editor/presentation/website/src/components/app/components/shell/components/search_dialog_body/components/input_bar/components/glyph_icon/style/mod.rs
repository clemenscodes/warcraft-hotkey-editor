use tw_macro::tw;

classes! {
    base: tw![
        "block",
        "shrink-0",
        "w-4.5",
        "h-4.5",
        "text-warcraft-gold",
        "pointer-events-none",
        "[&_svg]:block",
        "[&_svg]:w-full",
        "[&_svg]:h-full",
    ],
    desktop: tw![
        "desktop:w-5.5",
        "desktop:h-5.5",
    ],
    wide_desktop: tw![
        "wide_desktop:w-7.75",
        "wide_desktop:h-7.75",
    ],
    widest_desktop: tw![
        "widest_desktop:w-8.5",
        "widest_desktop:h-8.5",
    ],
}
