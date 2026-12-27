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
    mobile: tw![
        "mobile:text-sm",
        "mobile:gap-2",
        "mobile:p-3",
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
    qhd: tw![
        "qhd:*:text-[1.6cqw]",
        "qhd:[@media(min-aspect-ratio:16/10)]:*:text-[2.15vh]",
    ],
    uhd: tw![
        "uhd:*:text-[1.6cqw]",
        "uhd:[@media(min-aspect-ratio:2/1)]:*:text-[2.15vh]",
    ],
}
