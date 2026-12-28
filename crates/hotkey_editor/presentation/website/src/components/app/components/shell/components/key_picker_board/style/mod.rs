use tw_macro::tw;

classes! {
    base: tw![
        "flex",
        "flex-row",
        "items-end",
        "justify-center",
        "gap-3",
        "w-full",
        "@container",
        "focus:outline-none",
    ],
    phone: tw![
        "phone:flex-col",
        "phone:items-stretch",
        "phone:gap-1.5",
    ],
    tablet: tw![
        "tablet:flex-col",
        "tablet:items-stretch",
        "tablet:gap-1.5",
    ],
    laptop: tw![
        "laptop:flex-col",
        "laptop:items-stretch",
        "laptop:gap-1.5",
    ],
}
