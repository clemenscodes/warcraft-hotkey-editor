use tw_macro::tw;

classes! {
    base: tw![
        "inline-flex",
        "[&_svg]:size-[1em]",
        "shrink-0",
        "text-warcraft-text-muted",
        "text-sm",
    ],
    desktop: tw![
        "desktop:text-md",
    ],
    wide_desktop: tw![
        "wide_desktop:text-lg",
    ],
    widest_desktop: tw![
        "widest_desktop:text-lg",
    ],
}
