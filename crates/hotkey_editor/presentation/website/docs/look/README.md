# The look

Every value of the look is a token of the theme in `tailwind.css`: the colors, one accent for every
race, the radii, the shadows and the face.

A component owns its shape and its parent owns its size. A component fills the box it is given and
measures its lengths in `cqi`, the width of its nearest container. A container cannot measure itself, so a
component that uses `cqi` is wrapped by a host that is the container. Where that host is absent, the
lengths belong to a larger ancestor and come out too large.

The bands `phone`, `tablet`, `laptop`, `desktop`, `wide_desktop` and `widest_desktop` change a layout in
steps. Between two bands the containers scale, so no style contains `clamp()`, `calc()`, `min()` or
`max()`, which would add bands nobody has named.

The class of a component is its identity. The browser suite selects by it, and no other component
styles through it.
