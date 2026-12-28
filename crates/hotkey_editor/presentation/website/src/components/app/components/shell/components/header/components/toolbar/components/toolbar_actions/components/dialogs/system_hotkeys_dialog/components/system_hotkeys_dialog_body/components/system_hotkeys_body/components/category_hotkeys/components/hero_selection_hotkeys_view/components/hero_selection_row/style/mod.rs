use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "grid",
        "grid-cols-[repeat(3,26rem)]",
        "gap-6",
    ],
    phone: tw![
        "phone:grid-cols-3",
        "phone:gap-2",
        "phone:w-full",
        "phone:[--slot-key-size:26cqi]",
        "phone:max-w-120",
    ],
    tablet: tw![
        "tablet:grid-cols-3",
        "tablet:gap-2",
        "tablet:w-full",
        "tablet:[--slot-key-size:26cqi]",
        "tablet:max-w-120",
    ],
    laptop: tw![
        "laptop:grid-cols-3",
        "laptop:gap-2",
        "laptop:w-full",
        "laptop:[--slot-key-size:26cqi]",
        "laptop:max-w-120",
    ],
    desktop: tw![
        "desktop:grid-cols-3",
        "desktop:gap-2",
        "desktop:w-full",
        "desktop:[--slot-key-size:26cqi]",
        "desktop:max-w-120",
    ],
    wide_desktop: tw![
        "wide_desktop:grid-cols-3",
        "wide_desktop:gap-2.75",
        "wide_desktop:w-full",
        "wide_desktop:[--slot-key-size:26cqi]",
        "wide_desktop:max-w-2xl",
    ],
    widest_desktop: tw![
        "widest_desktop:grid-cols-3",
        "widest_desktop:gap-3.5",
        "widest_desktop:w-full",
        "widest_desktop:[--slot-key-size:26cqi]",
        "widest_desktop:max-w-204",
    ],
}
