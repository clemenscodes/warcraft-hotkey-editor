use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "justify-center",
        "gap-1",
    ],
    phone: tw![
        "phone:gap-0.5",
        "phone:flex-wrap",
        "phone:[justify-content:var(--key-row-justify,center)]",
    ],
    tablet: tw![
        "tablet:gap-0.5",
        "tablet:flex-wrap",
        "tablet:[justify-content:var(--key-row-justify,center)]",
    ],
    laptop: tw![
        "laptop:gap-0.5",
        "laptop:flex-wrap",
        "laptop:[justify-content:var(--key-row-justify,center)]",
    ],
}
