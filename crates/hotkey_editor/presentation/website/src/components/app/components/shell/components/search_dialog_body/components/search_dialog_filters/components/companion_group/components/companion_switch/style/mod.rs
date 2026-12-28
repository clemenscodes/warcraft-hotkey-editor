use tw_macro::tw;

classes! {
    base: tw![
        "relative",
        "flex",
        "items-center",
        "justify-between",
        "gap-3",
        "py-2",
        "px-1",
        "text-warcraft-text-primary",
        "text-sm",
    ],
    desktop: tw![
        "desktop:gap-3.5",
        "desktop:py-2.5",
        "desktop:px-1.25",
        "desktop:text-md",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-5.25",
        "wide_desktop:py-3.5",
        "wide_desktop:px-1.75",
        "wide_desktop:text-lg",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-5.5",
        "widest_desktop:py-3.75",
        "widest_desktop:px-1.75",
        "widest_desktop:text-lg",
    ],
}
