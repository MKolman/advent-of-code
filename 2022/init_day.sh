#! /bin/bash
: ' This is a script to initialise your work on Advent of Code.
It will:
 - Open the problem statement in your browser.
 - Open source code files in visual studio code.
 - Download input using your session token.
 - Try to parse sample input from the problem statement.

Usage:
    ./init_day.sh [<day> [<session_token>]]
'

source .env
# Auto detect current date if no day number is given
DAY=${1:-$(( ($(date +%s) - $(date --date="2022-11-30" +%s) )/(60*60*24) ))}
ODAY=$(printf "%02d" $DAY) # 0 pad
SESSION=${2:-$SESSION}

# Open statement and code
xdg-open https://adventofcode.com/2022/day/$DAY
code src/day${ODAY}.rs golf/day${ODAY}.py

# Download
curl --cookie "session=$SESSION" https://adventofcode.com/2022/day/$DAY/input -o input/day$ODAY.txt &
curl https://adventofcode.com/2022/day/$DAY | python -c 'print(open(0).read().split("<pre><code>")[1].split("</code></pre>")[0],end="")' > input/day${ODAY}_sample.txt &
wait
