use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "w-full",
        "px-6",
        "py-5",
        "rounded-tile",
        "border",
        "border-warcraft-gold/45",
        "bg-warcraft-gold-dark/45",
        "text-center",
        "uppercase",
        "tracking-caps",
        "text-xl",
        "leading-prose",
        "text-warcraft-gold/85",
        "text-shadow-drop",
    ],
    phone: tw![
        "phone:text-sm",
        "phone:normal-case",
        "phone:tracking-normal",
    ],
    tablet: tw![
        "tablet:text-md",
    ],
    laptop: tw![
        "laptop:text-lg",
    ],
    desktop: tw![
        "desktop:text-lg",
    ],
    wide_desktop: tw![
        "wide_desktop:px-8.5",
        "wide_desktop:py-7",
        "wide_desktop:text-2xl",
    ],
    widest_desktop: tw![
        "widest_desktop:px-10.25",
        "widest_desktop:py-8.5",
        "widest_desktop:text-3xl",
    ],
}
