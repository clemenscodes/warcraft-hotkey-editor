use tw_macro::tw;
classes! {
    base: tw![
        "flex",
        "items-center",
        "gap-1.5",
        "w-full",
        "text-left",
        "py-1.5",
        "px-1",
        "text-md",
        "uppercase",
        "tracking-heading",
        "border-b",
        "border-warcraft-blue-deep",
        "cursor-pointer",
        "transition-colors",
        "duration-fast",
        "text-warcraft-text-faint",
        "hover:text-warcraft-gold",
        "focus:outline-none",
        "kb-focus:text-warcraft-gold",
    ],
    phone: tw![
        "phone:text-sm",
    ],
    tablet: tw![
        "tablet:col-span-full",
        "tablet:text-base",
    ],
    laptop: tw![
        "laptop:col-span-full",
        "laptop:text-md",
    ],
    desktop: tw![
        "desktop:col-span-full",
    ],
    wide_desktop: tw![
        "wide_desktop:col-span-full",
    ],
    widest_desktop: tw![
        "widest_desktop:col-span-full",
    ],
}
