use tw_macro::tw;

classes! {
    base: tw![
        "@container",
        "flex",
        "items-stretch",
        "flex-1",
        "min-w-0",
        "h-24",
        "*:text-[9cqi]",
    ],
    phone: tw![
        "phone:*:text-2xs",
    ],
    desktop: tw![
        "desktop:h-29",
    ],
    wide_desktop: tw![
        "wide_desktop:h-41.5",
    ],
    widest_desktop: tw![
        "widest_desktop:h-45",
    ],
}
