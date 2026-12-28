use tw_macro::tw;
classes! {
    base: tw![
        "group/editable-keycap",
        "[--keycap-radius:var(--radius-tile)]",
        "flex",
        "items-center",
        "justify-center",
        "w-auto",
        "min-w-20",
        "h-full",
        "p-0",
        "text-xl",
        "whitespace-nowrap",
        "tracking-normal",
        "cursor-pointer",
        "kb-focus:outline-none",
        "kb-focus:shadow-glow-soft",
    ],
    phone: tw![
        "phone:min-w-[3.5em]",
        "phone:text-[1.2em]",
    ],
    tablet: tw![
        "tablet:min-w-[3.5em]",
        "tablet:text-[1.2em]",
    ],
    laptop: tw![
        "laptop:min-w-[3.5em]",
        "laptop:text-[1.2em]",
    ],
    desktop: tw![
        "desktop:min-w-[3.5em]",
        "desktop:text-[1.2em]",
    ],
    wide_desktop: tw![
        "wide_desktop:min-w-[3.5em]",
        "wide_desktop:text-[1.2em]",
    ],
    widest_desktop: tw![
        "widest_desktop:min-w-[3.5em]",
        "widest_desktop:text-[1.2em]",
    ],
}
