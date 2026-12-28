use tw_macro::tw;

classes! {
    base: tw![
        "flex",
        "gap-1",
        "p-0.75",
        "border",
        "border-warcraft-gold/35",
        "rounded-panel",
        "bg-warcraft-bg-base",
        "*:flex-1",
    ],
    desktop: tw![
        "desktop:gap-1.25",
        "desktop:p-1",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-1.75",
        "wide_desktop:p-1.25",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-1.75",
        "widest_desktop:p-1.5",
    ],
}
