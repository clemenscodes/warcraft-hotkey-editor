use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "flex",
        "flex-col",
        "min-w-0",
        "py-1.5",
    ],
    mobile: tw![
        "mobile:w-full",
    ],
    laptop: tw![
        "laptop:w-full",
    ],
}
