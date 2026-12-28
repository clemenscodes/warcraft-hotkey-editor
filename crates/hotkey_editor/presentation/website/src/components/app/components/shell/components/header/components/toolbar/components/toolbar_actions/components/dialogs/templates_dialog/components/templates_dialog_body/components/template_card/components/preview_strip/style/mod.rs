use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "flex-row",
        "flex-nowrap",
        "items-start",
        "gap-8",
    ],
    phone: tw![
        "phone:items-stretch",
        "phone:gap-3",
        "phone:overflow-x-auto",
        "phone:overflow-y-hidden",
        "phone:overscroll-x-contain",
        "phone:touch-pan-x",
        "phone:touch-pan-y",
        "phone:snap-x",
        "phone:snap-mandatory",
        "phone:scrollbar-none",
        "phone:[&::-webkit-scrollbar]:hidden",
        "phone:*:w-full",
        "phone:*:shrink-0",
        "phone:*:basis-full",
        "phone:*:snap-start",
        "phone:*:snap-always",
    ],
    tablet: tw![
        "tablet:justify-center",
        "tablet:gap-2",
    ],
    laptop: tw![
        "laptop:justify-center",
        "laptop:gap-6",
    ],
    desktop: tw![
        "desktop:justify-center",
        "desktop:gap-6",
    ],
    wide_desktop: tw![
        "wide_desktop:justify-center",
        "wide_desktop:gap-8.5",
    ],
    widest_desktop: tw![
        "widest_desktop:justify-center",
        "widest_desktop:gap-10.25",
    ],
}
