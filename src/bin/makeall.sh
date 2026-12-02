for i in {1..24}
do
  if [ -e "day${i}.rs" ]; then
    rustc day${i}.rs
    echo ━━━━━━━━━━━━━━━━━━━━━━━━
    echo $'\n'Day ${i} timing:
    time ./day${i}
    rm day${i}
  fi
done
