use tw_macro::tw;
classes! {
    base: tw![
        "@container",
        "grid",
        "grid-cols-[auto_minmax(0,1fr)]",
        "grid-rows-[auto_1fr]",
        "items-stretch",
        "gap-x-[1em]",
        "gap-y-[0.75em]",
        "min-w-0",
        "relative",
        "size-full",
    ],
    phone: tw![
        "phone:gap-x-[3.74cqi]",
        "phone:gap-y-[1.2cqi]",
    ],
}
