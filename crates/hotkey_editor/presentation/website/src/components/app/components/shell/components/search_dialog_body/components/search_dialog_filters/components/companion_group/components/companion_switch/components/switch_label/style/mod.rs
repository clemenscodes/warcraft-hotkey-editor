use tw_macro::tw;

classes! {
    base: tw![
        "inline-flex",
        "items-center",
        "gap-1.5",
        "text-warcraft-text-primary",
        "text-sm",
    ],
    desktop: tw![
        "desktop:gap-1.75",
        "desktop:text-md",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-2.5",
        "wide_desktop:text-lg",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-2.75",
        "widest_desktop:text-lg",
    ],
}
