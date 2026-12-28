use tw_macro::tw;

classes! {
    base: tw![
        "@container",
        "grid",
        "grid-cols-2",
        "[grid-template-areas:'vitality_attributes'_'combat_defense']",
        "items-stretch",
        "gap-x-[2.5em]",
        "gap-y-[1.5em]",
        "p-[1.25em]",
        "bg-warcraft-bg-base/55",
        "border",
        "border-warcraft-blue-deep",
        "rounded-card",
    ],
    phone: tw![
        "phone:flex",
        "phone:flex-col",
        "phone:gap-[1.82cqi]",
        "phone:p-[1.82cqi]",
    ],
    tablet: tw![
        "tablet:has-[>.attributes-statistics-host:empty]:[grid-template-areas:'vitality_defense'_'combat_defense']",
    ],
    laptop: tw![
        "laptop:has-[>.attributes-statistics-host:empty]:[grid-template-areas:'vitality_defense'_'combat_defense']",
    ],
    desktop: tw![
        "desktop:has-[>.attributes-statistics-host:empty]:[grid-template-areas:'vitality_defense'_'combat_defense']",
    ],
    wide_desktop: tw![
        "wide_desktop:has-[>.attributes-statistics-host:empty]:[grid-template-areas:'vitality_defense'_'combat_defense']",
    ],
    widest_desktop: tw![
        "widest_desktop:has-[>.attributes-statistics-host:empty]:[grid-template-areas:'vitality_defense'_'combat_defense']",
    ],
}
