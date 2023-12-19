SESSION_TOKEN=$(file < session_token_secret.txt)
.PRECIOUS: %.in %.aoc %.out

# Dummy target to always rerun the commands
always-rerun:

dl_tmp/:
	mkdir $@

dl_tmp/aoc-lang-x86_64-unknown-linux-gnu.tar.gz: dl_tmp/ always-rerun
	curl -o $@ -L https://github.com/MKolman/aoc-lang/releases/latest/download/aoc-lang-x86_64-unknown-linux-gnu.tar.gz

aoc-lang: dl_tmp/aoc-lang-x86_64-unknown-linux-gnu.tar.gz always-rerun
	tar -xzf $< -C dl_tmp/
	mv dl_tmp/aoc-lang aoc-lang
	rm -rf dl_tmp/

%.in:
	curl "https://adventofcode.com/2023/day/$*/input" \
		-o $@ \
		-H 'authority: adventofcode.com' \
		-H 'cache-control: no-cache' \
		-H "cookie: session=${SESSION_TOKEN}" \
		-H 'pragma: no-cache' \
		--compressed

%.aoc:
	touch $@

work/%: %.in %.aoc
	code $*.aoc $*.in
	xdg-open "https://adventofcode.com/2023/day/$*" 2> /dev/null > /dev/null

%.out: %.in %.aoc always-rerun
	./aoc-lang $*.aoc < $< > $@

submit/%/1: %.out dl_tmp/
	curl 'https://adventofcode.com/2023/day/$*/answer' \
		-o 'dl_tmp/$*_1.html' \
		-H 'authority: adventofcode.com' \
		-H 'cache-control: no-cache' \
		-H 'content-type: application/x-www-form-urlencoded' \
		-H "cookie: session=${SESSION_TOKEN}" \
		-H 'origin: https://adventofcode.com' \
		-H 'pragma: no-cache' \
		-H 'referer: https://adventofcode.com/2023/day/1' \
		-H 'upgrade-insecure-requests: 1' \
		--data-raw "level=1&answer=$(shell head -n1 $<)" \
		--compressed
	xdg-open dl_tmp/$*_1.html 2> /dev/null > /dev/null

submit/%/2: %.out dl_tmp/
	curl 'https://adventofcode.com/2023/day/$*/answer' \
		-o 'dl_tmp/$*_2.html' \
		-H 'authority: adventofcode.com' \
		-H 'cache-control: no-cache' \
		-H 'content-type: application/x-www-form-urlencoded' \
		-H "cookie: session=${SESSION_TOKEN}" \
		-H 'origin: https://adventofcode.com' \
		-H 'pragma: no-cache' \
		-H 'referer: https://adventofcode.com/2023/day/1' \
		-H 'upgrade-insecure-requests: 1' \
		--data-raw "level=2&answer=$(shell tail -n1 $<)" \
		--compressed
	xdg-open dl_tmp/$*_2.html 2> /dev/null > /dev/null

test:
	for i in {1..25}; do \
		if [ -f $$i.aoc ]; then \
			echo Day $$i; \
			./aoc-lang $$i.aoc < $$i.in | diff $$i.out -; \
		fi; \
	done
