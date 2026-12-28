use tw_macro::tw;

classes! {
    base: tw![
        "grid",
        "grid-cols-[1fr_auto_1fr]",
        "items-start",
        "justify-items-center",
        "gap-[2.88cqi]",
        "w-full",
    ],
    phone: tw![
        "phone:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]",
        "phone:justify-items-stretch",
        "phone:gap-[2cqi]",
    ],
    tablet: tw![
        "tablet:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]",
        "tablet:justify-items-stretch",
        "tablet:gap-[2cqi]",
    ],
    laptop: tw![
        "laptop:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]",
        "laptop:justify-items-stretch",
        "laptop:gap-[2cqi]",
    ],
}
