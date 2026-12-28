use tw_macro::tw;

classes! {
    base: tw![
        "block",
        "shrink-0",
        "w-3.5",
        "h-3.5",
        "pointer-events-none",
        "[&_svg]:block",
        "[&_svg]:w-full",
        "[&_svg]:h-full",
    ],
    desktop: tw![
        "desktop:w-4.25",
        "desktop:h-4.25",
    ],
    wide_desktop: tw![
        "wide_desktop:w-6",
        "wide_desktop:h-6",
    ],
    widest_desktop: tw![
        "widest_desktop:w-6.5",
        "widest_desktop:h-6.5",
    ],
}
