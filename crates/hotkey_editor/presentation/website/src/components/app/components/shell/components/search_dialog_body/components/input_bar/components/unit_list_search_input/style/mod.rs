use tw_macro::tw;

classes! {
    base: tw![
        "flex-1",
        "min-w-0",
        "w-full",
        "h-full",
        "pr-3.5",
        "py-0",
        "bg-transparent",
        "border-0",
        "text-base",
        "tracking-label",
        "placeholder:italic",
        "text-white",
        "placeholder:text-warcraft-text-primary/50",
        "kb-focus:outline-none",
        "[&::-webkit-search-cancel-button]:appearance-none",
    ],
    desktop: tw![
        "desktop:pr-4.25",
        "desktop:text-md",
    ],
    wide_desktop: tw![
        "wide_desktop:pr-6",
        "wide_desktop:text-xl",
    ],
    widest_desktop: tw![
        "widest_desktop:pr-6.5",
        "widest_desktop:text-2xl",
    ],
}
