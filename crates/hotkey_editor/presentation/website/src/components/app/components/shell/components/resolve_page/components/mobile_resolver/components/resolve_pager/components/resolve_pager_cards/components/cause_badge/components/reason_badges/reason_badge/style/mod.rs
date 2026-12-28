use tw_macro::tw;

classes! {
    base: tw![
        "flex-none",
        "inline-flex",
        "items-center",
        "px-[1.35cqi]",
        "py-[0.45cqi]",
        "rounded-tile",
        "text-lg",
        "uppercase",
        "tracking-label",
        "border",
        "border-solid",
        "text-shadow-drop",
        "whitespace-nowrap",
        "text-(--reason-color)",
        "border-[color-mix(in_oklab,var(--reason-color)_60%,transparent)]",
        "bg-[color-mix(in_oklab,var(--reason-color)_12%,transparent)]",
    ],
    phone: tw![
        "phone:text-[0.8em]",
    ],
    tablet: tw![
        "tablet:text-[0.9em]",
    ],
    laptop: tw![
        "laptop:text-[0.9em]",
    ],
    desktop: tw![
        "desktop:text-[0.9em]",
    ],
    wide_desktop: tw![
        "wide_desktop:text-[0.9em]",
    ],
    widest_desktop: tw![
        "widest_desktop:text-[0.9em]",
    ],
}
