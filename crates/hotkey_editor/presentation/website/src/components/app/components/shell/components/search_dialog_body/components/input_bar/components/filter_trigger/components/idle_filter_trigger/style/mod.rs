use tw_macro::tw;

classes! {
    base: tw![
        "relative",
        "flex",
        "items-center",
        "justify-center",
        "gap-1.5",
        "self-stretch",
        "px-3",
        "border-0",
        "border-r",
        "border-warcraft-gold/30",
        "bg-transparent",
        "text-warcraft-gold",
        "cursor-pointer",
        "transition-[background,color]",
        "duration-base",
        "hover:text-white",
        "focus:outline-none",
        "kb-focus:text-white",
    ],
    desktop: tw![
        "desktop:gap-1.75",
        "desktop:px-3.5",
    ],
    wide_desktop: tw![
        "wide_desktop:gap-2.5",
        "wide_desktop:px-5.25",
    ],
    widest_desktop: tw![
        "widest_desktop:gap-2.75",
        "widest_desktop:px-5.5",
    ],
}
