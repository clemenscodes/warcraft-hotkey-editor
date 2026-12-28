use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "flex",
        "items-center",
        "justify-between",
        "gap-3.5",
        "min-h-0",
    ],
    phone: tw![
        "phone:flex-row",
        "phone:items-center",
        "phone:gap-2",
        "phone:w-full",
        "phone:min-w-0",
    ],
    tablet: tw![
        "tablet:flex-row",
        "tablet:items-center",
        "tablet:gap-2",
        "tablet:w-full",
        "tablet:min-w-0",
    ],
    laptop: tw![
        "laptop:flex-row",
        "laptop:items-center",
        "laptop:gap-2",
        "laptop:w-full",
        "laptop:min-w-0",
    ],
}
