# The components

The render tree of the website is its directory tree, rooted in `App`. A component lives in the
directory `components` of the component that renders it, and its directory, its name and its class are
the same word. A leaf that several siblings render lives in `shared` of their nearest common parent.
Such a sharing is counted by the uses in the code, never expected.

## The parts of a component

| Module | What it contains |
|---|---|
| `mod.rs` | the component: a list of hooks and then pure markup |
| `presentation` | the builder that shapes everything the markup shows |
| `view` | the properties a parent hands over |
| `model` | the values the component makes from its view, and nobody else |
| `style` | the one class, through `classes!` |
| `data` | the texts and the content |

A component renders and does not compute. The markup contains no branch that builds a value and no
rule about a key or a slot. Data reaches a child as named fields. An `Element` is never a property,
except in the frames of `dioxus-kit`, which render the content of a dialog or a tooltip.

## Hosts and leaves

A host reads the services and hands plain values to a leaf, which knows no service. The host is also
the container its leaf measures itself against.

A look is reused by composing the component that owns it, never by sharing its style. Looks that
exclude each other are components of their own, and a parent chooses between them, so no component
has a table of states.

## The pages

`Shell` renders the header, the page of the route and the footer. The editor page chooses by the width of
the window: from a wide desktop on it shows the list of units beside the unit, below it shows the pager.

The pager mounts only a window of its cards around the selected one, and mounts more while a person still
scrolls, a few at a time, because one large mount is a visible stutter. Only the card on which the
scrolling comes to rest becomes the selected unit. A selection from outside, such as a race banner,
moves the pager, and the selection the scrolling made itself does not.

A button that opens a dialog remembers at the press whether the dialog was open, because the press
closes an open dialog before the click arrives.
