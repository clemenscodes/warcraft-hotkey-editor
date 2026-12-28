use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "flex",
        "flex-col",
        "gap-10",
        "items-stretch",
        "flex-none",
        "min-h-0",
    ],
    desktop: tw![
        "desktop:flex-[1_1_0]",
    ],
    wide_desktop: tw![
        "wide_desktop:flex-[1_1_0]",
    ],
    widest_desktop: tw![
        "widest_desktop:flex-[1_1_0]",
    ],
}
