use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "min-w-0",
        "empty:hidden",
        "[grid-area:defense]",
    ],
    phone: tw![
        "phone:order-4",
    ],
    tablet: tw![
        "tablet:order-4",
    ],
    laptop: tw![
        "laptop:order-4",
    ],
}
