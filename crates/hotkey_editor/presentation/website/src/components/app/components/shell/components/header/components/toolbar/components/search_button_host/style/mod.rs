use tw_macro::tw;

classes! {
    base: tw![
        "inline-flex",
        "shrink-0",
        "@container",
        "h-full",
        "aspect-square",
    ],
    desktop: tw![
        "desktop:hidden",
    ],
    wide_desktop: tw![
        "wide_desktop:hidden",
    ],
    widest_desktop: tw![
        "widest_desktop:hidden",
    ],
}
