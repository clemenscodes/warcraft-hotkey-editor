use tw_macro::tw;

classes! {
    base: tw![
        "@container",
        "hidden",
        "items-center",
        "justify-center",
        "h-full",
        "aspect-39/10",
    ],
    desktop: tw![
        "desktop:flex",
    ],
    wide_desktop: tw![
        "wide_desktop:flex",
    ],
    widest_desktop: tw![
        "widest_desktop:flex",
    ],
}
