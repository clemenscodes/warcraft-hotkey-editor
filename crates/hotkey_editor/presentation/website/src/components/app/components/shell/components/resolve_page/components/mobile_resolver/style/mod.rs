use tw_macro::tw;

classes! {
    base: tw![
        "flex",
        "flex-col",
        "flex-1",
        "min-h-0",
        "min-w-0",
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
