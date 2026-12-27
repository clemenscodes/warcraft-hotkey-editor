use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "relative",
        "flex",
        "items-center",
        "justify-center",
        "gap-[2.69cqi]",
        "w-full",
    ],
    mobile: tw![
        "mobile:flex-1",
        "mobile:flex-col",
        "mobile:justify-center",
        "mobile:gap-[1em]",
    ],
    tablet: tw![
        "tablet:justify-between",
    ],
    laptop: tw![
        "laptop:justify-between",
    ],
    desktop: tw![
        "desktop:justify-between",
    ],
    qhd: tw![
        "qhd:justify-between",
    ],
    uhd: tw![
        "uhd:justify-between",
    ],
}
