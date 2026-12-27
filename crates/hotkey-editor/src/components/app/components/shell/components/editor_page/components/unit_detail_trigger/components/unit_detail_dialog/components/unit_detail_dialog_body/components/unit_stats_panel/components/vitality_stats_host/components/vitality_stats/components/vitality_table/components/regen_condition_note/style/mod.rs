use tw_macro::tw;
classes! {
    base: tw![
        "col-span-3",
        "flex",
        "items-center",
        "justify-end",
        "gap-[0.35em]",
        "text-warcraft-text-secondary",
        "[&>span]:inline-flex",
        "[&_svg]:size-[1em]",
    ],
}
