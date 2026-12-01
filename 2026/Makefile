SHELL := /bin/bash

.PRECIOUS: in/%.txt in/%.sample

dl_tmp/:
	mkdir $@

out/%.txt: src/%.py in/%.txt
	python3 $< < in/$*.txt > $@
	cat $@

in/%.sample:
	curl "https://adventofcode.com/2026/day/$$(expr $* + 0)" | python get_sample.py > $@

in/%.txt:
	curl "https://adventofcode.com/2026/day/$$(expr $* + 0)/input" \
		-o $@ \
		-H 'authority: adventofcode.com' \
		-H 'cache-control: no-cache' \
		-H "cookie: session=${SESSION_TOKEN}"

sample/%: src/%.py in/%.sample
	python3 $< < in/$*.sample

start/%: in/%.txt
	code src/$*.py in/$*.txt
	xdg-open "https://adventofcode.com/2026/day/$$(expr $* + 0)" 2> /dev/null > /dev/null

submit/%/1: out/%.txt dl_tmp/
	curl "https://adventofcode.com/2026/day/$$(expr $* + 0)/answer" \
		-o 'dl_tmp/$*_1.html' \
		-H 'authority: adventofcode.com' \
		-H 'cache-control: no-cache' \
		-H 'content-type: application/x-www-form-urlencoded' \
		-H "cookie: session=${SESSION_TOKEN}" \
		-H 'origin: https://adventofcode.com' \
		-H 'pragma: no-cache' \
		-H 'referer: https://adventofcode.com/2026/day/1' \
		-H 'upgrade-insecure-requests: 1' \
		--data-raw "level=1&answer=$(shell head -n1 $<)" \
		--compressed
	xdg-open dl_tmp/$*_1.html 2> /dev/null > /dev/null

submit/%/2: out/%.txt dl_tmp/
	curl "https://adventofcode.com/2026/day/$$(expr $* + 0)/answer" \
		-o 'dl_tmp/$*_2.html' \
		-H 'authority: adventofcode.com' \
		-H 'cache-control: no-cache' \
		-H 'content-type: application/x-www-form-urlencoded' \
		-H "cookie: session=${SESSION_TOKEN}" \
		-H 'origin: https://adventofcode.com' \
		-H 'pragma: no-cache' \
		-H 'referer: https://adventofcode.com/2026/day/1' \
		-H 'upgrade-insecure-requests: 1' \
		--data-raw "level=2&answer=$(shell tail -n1 $<)" \
		--compressed
	xdg-open dl_tmp/$*_2.html 2> /dev/null > /dev/null
