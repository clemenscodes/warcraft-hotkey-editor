use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "flex",
        "flex-col",
        "min-w-0",
        "shrink-0",
        "py-1.5",
    ],
    wide_desktop: tw![
        "wide_desktop:py-2",
    ],
    widest_desktop: tw![
        "widest_desktop:py-2.5",
    ],
}
