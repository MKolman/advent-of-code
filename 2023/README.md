# Advent of code 2023

I wrote all the solutions to Advent of code 2023 in [Another Obscure Coding Language (AOCLang)](https://aoc-lang.kolman.si). A language I created for this purpose.

## How to run

Download and extract [the latest release of AOCLang](https://github.com/MKolman/aoc-lang/releases/latest) to get the executable `aoc-lang`.
You can do that automatically by running

```bash
make aoc-lang
```

Then run the solutions with:

```bash
./aoc-lang 1.aoc < 1.in
```

## Helper make functions

Makefile includes other helpful scripts like downloading inputs

```bash
make 1.in
```

and submitting results where `submit/<day>/<part>` takes the `<part>` line of `<day>.in` and submits it as the result:

```bash
make submit/10/1
```

For any of the Advent of code funtions to work you need to save your AoC session token into `session_token_secret.txt`.

There's also `work/<day>` that will automatically

- open `<day>.aoc` source in visual studio code,
- download your input file for the given day into `<day>.in`,
- open the input file in visual studio code,
- open a browser tab with instructions for that day.
