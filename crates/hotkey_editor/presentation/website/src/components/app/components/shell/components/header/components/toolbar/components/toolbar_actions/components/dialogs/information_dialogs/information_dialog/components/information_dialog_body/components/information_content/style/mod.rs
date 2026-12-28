use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "flex",
        "flex-col",
        "items-center",
        "justify-center",
        "gap-10",
        "flex-1",
        "w-full",
        "max-w-280",
        "self-center",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-14",
        "wide_desktop:max-w-392",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-17",
        "widest_desktop:max-w-476",
    ],
}
