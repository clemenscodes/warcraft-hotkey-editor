use tw_macro::tw;

classes! {
    base: tw![
        "absolute",
        "top-0.5",
        "left-0.5",
        "w-4.5",
        "h-4.5",
        "rounded-full",
        "bg-warcraft-text-muted",
        "transition-[left,background]",
        "duration-base",
        "group-aria-pressed:left-5",
        "group-aria-pressed:bg-warcraft-gold",
    ],
    desktop: tw![
        "desktop:top-0.5",
        "desktop:left-0.5",
        "desktop:w-5.5",
        "desktop:h-5.5",
        "desktop:group-aria-pressed:left-6",
    ],
    wide_desktop: tw![
        "wide_desktop:top-0.75",
        "wide_desktop:left-0.75",
        "wide_desktop:w-7.75",
        "wide_desktop:h-7.75",
        "wide_desktop:group-aria-pressed:left-8.75",
    ],
    widest_desktop: tw![
        "widest_desktop:top-1",
        "widest_desktop:left-1",
        "widest_desktop:w-8.5",
        "widest_desktop:h-8.5",
        "widest_desktop:group-aria-pressed:left-9.25",
    ],
}
