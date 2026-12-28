# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

The hotkey editor edits the file `CustomKeys.txt` of Warcraft III: Reforged in the browser. A person
opens the page, builds a layout of keys and positions, downloads the file and puts it into the folder
of the game. There is no server, no database and no account.

The game itself changes only keys, and its option for a grid leaves the conflicts between units
unsolved. A conflict cannot be solved for one unit alone: the file names abilities and not units, so
the units that share an ability share its key and its position, and a move for one unit breaks another.
The editor resolves these chains by an algorithm, and that is its value.

The editor was made together with Back2Warcraft, whose casters know which button the game really
shows. A decision that looks arbitrary from the outside usually states such knowledge, so nobody
replaces it because another one looks more logical.

## Who it is for

Every player of Warcraft III, in every mode. They know the game, its settings and a part of the syntax
of the file, so no text explains the game to them.

- **The layout builder** wants a layout of their own, position and key together. The product is made
  for this person first.
- **The preset adopter** takes a finished template, and becomes a layout builder where it does not fit.
- **The player whose file the options menu of the game has overwritten** needs a copy outside of the
  game that they can download again.
- **The seeker of a raw code** needs the code of an ability, which the game shows nowhere.
- **The mobile planner** edits on a phone. The phone has the same functions as the desktop.

## Requirements

### The command card

- A person drags a button of the command card to another slot, with the pointer, the finger or the
  keyboard. The button in the target slot changes sides, or the move is refused with its reason.
- Every menu of a unit is edited in the same way: the command card, the build menu, the uprooted form
  and the research menu.
- A person sets the key, the research key, the key of the off state and the key of the upgraded form,
  and learns at once which button on the same card has that key already.
- A choice decides whether a move changes the key as well.
- The drag is the center of the product. A change that makes it slower or less reliable is a defect.

### Conflicts

- The page of collisions lists the collisions of slots between units, the collisions of slots inside a
  unit and the collisions of keys inside a unit.
- The page of the resolver shows every move of its plan with its reason and the obstacles without a
  solution, and a person adopts the plan afterwards.

### Files and templates

- The first visit starts with the hotkeys of the game, every position written out.
- A person uploads a file, which is read over those hotkeys and normalized, sees the text and
  downloads it. The download is the exact text in the storage.
- Templates for QWERTY, QWERTZ and AZERTY show a preview before a person adopts one.
- A grid layout names a letter for every slot and is written to every hotkey at once.

### Safety

- Every change is stored at once and is there after a reload.
- Every change can be undone and redone, after a reload as well.

### Navigation

- Human, Orc, Night Elf, Undead and Neutral are five equal races. Neutral contains the heroes of the
  tavern, the mercenaries and the creeps.
- The search looks through every unit and ability of every race, and narrows by race and mode.
- Every page, unit and collision has an address of its own that can be shared.
- Below the width of a wide desktop, a pager with one card per unit replaces the list of units.

### The phone

- Undo and redo are one tap away.
- The letters of the grid layout change sides under the finger as well.
- The pager narrows to a mode or a race.
- The page starts without a network once it was loaded.

### Help beyond the file

- The download reminds a person of the write protection of the file and warns of the options menu of
  the game, which discards positions.
- The editor explains why the items of a shop have no key in the file.
- A person marks a unit as finished.

## Approach

The data of the game comes from `warcraft-data`, which reads it from the archive of the game, so a
patch reaches the editor without work by hand. The rules of the hotkeys, the parser of the file, the
normalization, the collisions and the resolver are the domain, and its crates come from there too.

This repository contains the family `hotkey_editor`: the application with its commands and queries, the
repositories over the local storage of the browser, and the website, a program in WebAssembly built
with Dioxus.

- The local storage is the one source of truth. A signal is a cache of it.
- The stored text is normalized. No component asks where a button would end up: the answer is in the
  text already.
- The download is a copy of the stored text and derives nothing.
- Which dialog is open or which unit is selected is a state of the page and never reaches the file.
- The website is a static bundle under the base path `warcraft-hotkey-editor`.
