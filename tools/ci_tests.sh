# ci_tests.sh TESTS.EXE PART PARTS : every PARTS-th test of the program, beginning with the PART-th (from 0), each in a process of its own. JOBS at once, LIM seconds for each at most
X=$1; I=$2; N=$3; mkdir -p out; skip() { grep -v "^#" tools/card_tests.txt | grep .; }
$X --list 2>/dev/null | sed -n 's/: test$//p' | grep -v "walk::\|looks::" | grep -v -F "$(skip)" | sort | awk -v i=$I -v n=$N 'NR % n == i' > out/list.txt; echo "$(wc -l < out/list.txt) tests in part $I of $N"
one() { f=out/$(echo "$2" | tr ':' '_').txt; s=$SECONDS; timeout ${LIM:-1500} $1 --exact "$2" --test-threads 1 --nocapture > $f 2>&1; echo "$? $((SECONDS-s))s $2"; }; export -f one
xargs -P ${JOBS:-3} -I{} bash -c "one $X {}" < out/list.txt | tee out/result.txt; bad=0
while read -r c t n; do [ "$c" = 0 ] && continue; if grep -q -x -F "$n" tools/known_failures.txt; then echo "::notice::$n fails, as is known"; else bad=1; echo "::error::$n failed (code $c, 124 = took too long)"; tail -c 3000 out/$(echo "$n" | tr ':' '_').txt; fi; done < out/result.txt
[ $(wc -l < out/result.txt) = $(wc -l < out/list.txt) ] || { echo "::error::some tests gave no answer"; bad=1; }; exit $bad
