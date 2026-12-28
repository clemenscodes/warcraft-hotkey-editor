use tw_macro::tw;

classes! {
    base: tw![
        "@container",
        "group/editable-keycap",
        "flex",
        "items-center",
        "justify-center",
        "size-full",
        "p-0",
        "text-5xl",
        "focus:outline-none",
        "kb-focus:outline-none",
    ],
    phone: tw![
        "phone:aspect-square",
        "phone:text-2xl",
    ],
    tablet: tw![
        "tablet:aspect-square",
        "tablet:text-[10cqi]",
    ],
    laptop: tw![
        "laptop:aspect-square",
        "laptop:text-[10cqi]",
    ],
    desktop: tw![
        "desktop:aspect-square",
        "desktop:text-[10cqi]",
    ],
    wide_desktop: tw![
        "wide_desktop:aspect-square",
        "wide_desktop:text-[10cqi]",
    ],
    widest_desktop: tw![
        "widest_desktop:aspect-square",
        "widest_desktop:text-[10cqi]",
    ],
}
