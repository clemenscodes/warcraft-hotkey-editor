use tw_macro::tw;

classes! {
    base: tw![
        "inline-flex",
        "items-center",
        "justify-center",
        "flex-none",
        "w-4",
        "h-4",
        "p-0",
        "rounded-full",
        "border",
        "border-warcraft-gold/45",
        "bg-transparent",
        "text-warcraft-text-secondary",
        "text-2xs",
        "font-bold",
        "leading-none",
        "cursor-pointer",
        "transition-[color,border-color]",
        "duration-base",
        "hover:text-warcraft-gold",
        "hover:border-warcraft-gold",
        "focus:outline-none",
        "kb-focus:text-white",
        "kb-focus:border-white",
    ],
    desktop: tw![
        "desktop:w-4.75",
        "desktop:h-4.75",
        "desktop:text-xs",
    ],
    wide_desktop: tw![
        "wide_desktop:w-7",
        "wide_desktop:h-7",
        "wide_desktop:text-base",
    ],
    widest_desktop: tw![
        "widest_desktop:w-7.5",
        "widest_desktop:h-7.5",
        "widest_desktop:text-md",
    ],
}
