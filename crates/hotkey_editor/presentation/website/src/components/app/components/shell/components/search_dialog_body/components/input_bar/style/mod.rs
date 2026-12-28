use tw_macro::tw;

classes! {
    base: tw![
        "relative",
        "z-40",
        "flex",
        "items-center",
        "gap-2",
        "min-w-0",
        "flex-none",
        "h-11",
        "rounded-panel",
        "border",
        "border-warcraft-gold/45",
        "bg-warcraft-bg-base",
        "shadow-bevel",
        "overflow-hidden",
        "has-[:focus-visible]:border-warcraft-gold",
        "has-[:focus-visible]:shadow-ring",
    ],
    desktop: tw![
        "desktop:z-70",
        "desktop:gap-2.5",
        "desktop:h-13.25",
    ],
    wide_desktop: tw![
        "wide_desktop:z-70",
        "wide_desktop:gap-3.5",
        "wide_desktop:h-19",
    ],
    widest_desktop: tw![
        "widest_desktop:z-70",
        "widest_desktop:gap-3.75",
        "widest_desktop:h-20.5",
    ],
}
