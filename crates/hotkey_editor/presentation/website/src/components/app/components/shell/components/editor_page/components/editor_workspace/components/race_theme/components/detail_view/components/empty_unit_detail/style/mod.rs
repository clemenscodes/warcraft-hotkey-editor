use tw_macro::tw;

classes! {
    base: tw![
        "flex",
        "flex-col",
        "items-center",
        "justify-center",
        "min-w-0",
        "min-h-64",
        "p-8",
        "border",
        "border-warcraft-blue-deep",
        "rounded-container",
        "bg-panel-dark",
        "shadow-bevel",
        "text-warcraft-text-faint",
        "text-base",
        "italic",
    ],
    phone: tw![
        "phone:p-3.5",
        "phone:rounded-tile",
    ],
    tablet: tw![
        "tablet:p-3.5",
        "tablet:rounded-tile",
    ],
    laptop: tw![
        "laptop:p-3.5",
        "laptop:rounded-tile",
    ],
}
