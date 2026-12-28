use tw_macro::tw;
classes! {
    base: tw![
        "text-base",
        "leading-title",
        "pb-0.5",
        "min-w-0",
        "wrap-break-word",
    ],
    phone: tw![
        "phone:pb-0",
        "phone:text-sm",
        "phone:leading-heading",
    ],
    tablet: tw![
        "tablet:pb-0",
        "tablet:text-base",
        "tablet:leading-heading",
    ],
    laptop: tw![
        "laptop:pb-0",
        "laptop:text-md",
        "laptop:leading-heading",
    ],
    desktop: tw![
        "desktop:text-lg",
    ],
    wide_desktop: tw![
        "wide_desktop:text-lg",
    ],
    widest_desktop: tw![
        "widest_desktop:text-lg",
    ],
}
