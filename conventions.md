# conventions

less, but clear.

## words

- english, lowercase, plain. one word for each thing.
- short sentences. if a line can go, it goes.
- say only what is true today. no promises, no hype.
- a number is measured, or it says `not measured`.
- one joke per section, at most, and never in a number. the marginalia of a label are the exception:
  there, the jokes are the section.

## files

- `kebab-case`, named after what they are.
- variants go last: `-dark`, `-light`.
- one folder, one job:
  - `src/` is the engine.
  - `examples/` makes everything the repo shows. nothing is drawn by hand.
  - `works/` is the art: one folder per work, numbered, with its image, its detail and its label.
  - `lab/` is the notebook: the question behind each work.
  - `.github/readme/` is only for the readme: the cover, cards, loops and lettering. nothing there is a work.
  - `docs/` explains.
- a work is called by its number or its name, in kebab-case: `4` or `light-from-the-sky`. each work has one colour.
- a work has one frame: the shape of the screen it was made on, and a wider 8k. it is not cut again
  for other screens.

## commits

`type(scope): what changes`, in the imperative, lowercase, up to 72 characters, no period.

| type | for |
|---|---|
| `feat` | something new to see or run |
| `fix` | something that was wrong |
| `docs` | words |
| `refactor` | same result, better code |
| `ci` | what runs by itself |
| `chore` | upkeep |

the scope is the part it touches: `engine`, `works`, `cli`, `gallery`, `readme`. if none
fits, no scope.

one idea per commit. a branch is `type/short-name`.

## limits

- no secrets, no private names, no third-party widgets.
- every action is pinned to a commit.
- every page has to read well in dark and in light. a work is never cut again to fit a screen.
- motion is slow, loops without a cut, and never carries the meaning alone.
