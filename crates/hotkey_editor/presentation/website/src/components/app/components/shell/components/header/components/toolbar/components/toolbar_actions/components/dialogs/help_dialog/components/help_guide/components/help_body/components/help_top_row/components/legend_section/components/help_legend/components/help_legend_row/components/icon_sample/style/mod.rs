use tw_macro::tw;
classes! {
    base: tw![
        "inline-flex",
        "items-center",
        "justify-center",
        "shrink-0",
        "size-[3em]",
        "border",
        "border-warcraft-gold/40",
        "rounded-card",
        "bg-panel-gold-resting",
        "text-warcraft-gold",
        "[&_svg]:size-[2em]",
    ],
    phone: tw![
        "phone:size-[1.8em]",
        "phone:[&_svg]:size-[1.15em]",
    ],
    tablet: tw![
        "tablet:size-[1.8em]",
        "tablet:[&_svg]:size-[1.15em]",
    ],
    laptop: tw![
        "laptop:size-[1.8em]",
        "laptop:[&_svg]:size-[1.15em]",
    ],
    desktop: tw![
        "desktop:size-[1.8em]",
        "desktop:[&_svg]:size-[1.15em]",
    ],
    wide_desktop: tw![
        "wide_desktop:size-[1.8em]",
        "wide_desktop:[&_svg]:size-[1.15em]",
    ],
    widest_desktop: tw![
        "widest_desktop:size-[1.8em]",
        "widest_desktop:[&_svg]:size-[1.15em]",
    ],
}
