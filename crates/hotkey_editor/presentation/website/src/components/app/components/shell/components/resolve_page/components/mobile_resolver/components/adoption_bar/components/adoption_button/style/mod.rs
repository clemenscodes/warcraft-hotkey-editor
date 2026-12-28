use tw_macro::tw;
classes! {
    base: tw![
        "flex-none",
        "px-6",
        "py-2",
        "border",
        "border-warcraft-gold",
        "rounded-card",
        "cursor-pointer",
        "text-2xl",
        "text-warcraft-gold",
        "bg-panel-blue",
        "text-shadow-drop",
        "transition-[box-shadow,background]",
        "duration-fast",
        "hover:bg-panel-blue",
        "hover:shadow-glow",
        "kb-focus:outline-none",
        "kb-focus:shadow-focus",
        "disabled:opacity-60",
        "disabled:cursor-wait",
    ],
    phone: tw![
        "phone:px-3",
        "phone:py-1",
        "phone:text-sm",
    ],
    tablet: tw![
        "tablet:px-4",
        "tablet:py-1.5",
        "tablet:text-base",
    ],
    laptop: tw![
        "laptop:px-5",
        "laptop:py-2",
        "laptop:text-xl",
    ],
    desktop: tw![
        "desktop:px-5",
        "desktop:py-2",
        "desktop:text-xl",
    ],
    wide_desktop: tw![
        "wide_desktop:px-7",
        "wide_desktop:py-3",
        "wide_desktop:text-2xl",
    ],
    widest_desktop: tw![
        "widest_desktop:px-8",
        "widest_desktop:py-3.5",
        "widest_desktop:text-3xl",
    ],
}
