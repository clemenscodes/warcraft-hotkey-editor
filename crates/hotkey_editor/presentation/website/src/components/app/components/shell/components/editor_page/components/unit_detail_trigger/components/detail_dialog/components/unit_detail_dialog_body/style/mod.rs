use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "flex-1",
        "min-h-0",
        "flex",
        "flex-col",
        "gap-[1em]",
        "p-[1em]",
        "leading-heading",
        "overflow-y-auto",
        "overflow-x-clip",
        "overscroll-contain",
    ],
    phone: tw![
        "phone:text-sm",
        "phone:gap-2",
        "phone:p-3",
    ],
    tablet: tw![
        "tablet:text-md",
    ],
    laptop: tw![
        "laptop:text-md",
    ],
    desktop: tw![
        "desktop:*:text-[1.6cqw]",
        "desktop:[@media(min-aspect-ratio:16/10)]:*:text-[2.15vh]",
    ],
    wide_desktop: tw![
        "wide_desktop:*:text-[1.6cqw]",
        "wide_desktop:[@media(min-aspect-ratio:16/10)]:*:text-[2.15vh]",
    ],
    widest_desktop: tw![
        "widest_desktop:*:text-[1.6cqw]",
        "widest_desktop:[@media(min-aspect-ratio:2/1)]:*:text-[2.15vh]",
    ],
}
