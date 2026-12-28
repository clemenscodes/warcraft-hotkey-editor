use tw_macro::tw;

classes! {
    base: tw![
        "absolute",
        "inset-0",
        "z-20",
        "bg-warcraft-shadow/65",
        "cursor-pointer",
        "border-none",
        "p-0",
        "motion-safe:animate-fade-in",
        "motion-safe:aria-hidden:animate-fade-out",
        "aria-hidden:pointer-events-none",
    ],
    desktop: tw![
        "desktop:fixed",
        "desktop:z-60",
        "desktop:bg-transparent",
    ],
    wide_desktop: tw![
        "wide_desktop:fixed",
        "wide_desktop:z-60",
        "wide_desktop:bg-transparent",
    ],
    widest_desktop: tw![
        "widest_desktop:fixed",
        "widest_desktop:z-60",
        "widest_desktop:bg-transparent",
    ],
}
