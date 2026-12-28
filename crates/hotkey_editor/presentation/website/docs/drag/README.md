# The drag

A tile of a command card selects on a click and moves on a drag, so both start with the same press. The
press only records the start. A drag begins once the pointer has moved past a small threshold, and
only then does the tile capture the pointer and change a signal. A capture at the press would swallow the
click in Chromium.

On a touch screen a drag begins after a long press, so that a finger can still scroll the page. A finger
that moves before the press is long enough scrolls and cancels the drag. During a drag the page does
not scroll.

While a drag lasts, a copy of the tile follows the pointer and the target slot shows a ring. Escape ends
the drag without a move. The target is found under the position of the pointer, as the captured tile
receives every event.

A test of the drag moves the real pointer in steps. An event a script creates does not capture the
pointer and proves nothing.
