use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "flex-[1_1_0]",
        "justify-center",
        "min-w-0",
    ],
    mobile: tw![
        "mobile:flex-none",
        "mobile:w-[15em]",
        "mobile:max-w-full",
    ],
    tablet: tw![
        "tablet:flex-none",
        "tablet:w-[38%]",
    ],
    laptop: tw![
        "laptop:flex-none",
        "laptop:w-[38%]",
    ],
    desktop: tw![
        "desktop:flex-none",
        "desktop:w-[38%]",
    ],
    qhd: tw![
        "qhd:flex-none",
        "qhd:w-[38%]",
    ],
    uhd: tw![
        "uhd:flex-none",
        "uhd:w-[38%]",
    ],
}
