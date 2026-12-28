use tw_macro::tw;
classes! {
    base: tw![
        "grid",
        "grid-cols-1",
        "min-w-0",
        "shrink-0",
    ],
    tablet: tw![
        "tablet:w-full",
    ],
    laptop: tw![
        "laptop:grid-cols-4",
        "laptop:gap-4",
        "laptop:*:col-span-2",
        "laptop:*:only:col-start-2",
    ],
}
