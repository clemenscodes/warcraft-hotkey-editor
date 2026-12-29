# The grid layout

The text of a layout is its letters without a gap, the top row first: `QWERASDFZXCV` is the default. The
website stores this text, so its form never changes.

A letter that is assigned to a cell leaves the cell it had, and that cell takes the letter that was
replaced. So an assignment is always a swap, and the letters of a layout remain unique.
