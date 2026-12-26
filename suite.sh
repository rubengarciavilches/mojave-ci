# suite.sh <shard> <shards>: the engine's integration tests of one shard, ten at a time, each deleted after its run.
i=$1; n=$2; mkdir -p out; log=out/suite-$i.txt; t0=$SECONDS
sudo rm -rf /usr/local/lib/android /usr/share/dotnet /opt/ghc /usr/local/.ghcup; df -h / | tail -1
cargo build --locked -p engine 2>&1 | tail -2; echo "LIBS $((SECONDS-t0)) s, $(du -sh target | cut -f1), $(df -h / | tail -1)" | tee -a $log
bad=0
run(){ timeout 3000 cargo test --locked --no-fail-fast "$@" > /tmp/o 2>&1; s=$?; grep -E '^test result|^test .*FAILED|panicked at|^error|Running' /tmp/o >> $log; [ $s = 0 ] || { bad=1; echo "STATUS $s: $*" >> $log; tail -25 /tmp/o; }; echo "T $((SECONDS-t0)) s disk $(df --output=pcent / | tail -1) : ${*: -1}" | tee -a $log; }
if [ $i = 0 ]; then
  for p in $(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(*[p["name"] for p in json.load(sys.stdin)["packages"] if p["name"] not in ("engine",)])'); do run -p $p; find target/debug/deps -maxdepth 1 -type f -perm -u+x ! -name '*.so' -delete; done
else
  ls crates/engine/tests/*.rs | xargs -n1 basename -s .rs | awk -v i=$i -v n=$n 'NR%(n-1)==i-1' > /tmp/l
  [ $i = 1 ] && run -p engine --lib
  while mapfile -t -n 10 g && [ ${#g[@]} -gt 0 ]; do a=(); for t in "${g[@]}"; do a+=(--test $t); done; run -p engine "${a[@]}"; for t in "${g[@]}"; do rm -f target/debug/deps/$t-*; done; done < /tmp/l
fi
echo "DONE $((SECONDS-t0)) s bad=$bad"; grep -E '^test .*FAILED|STATUS' $log | head -60; exit $bad
