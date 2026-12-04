set -eu
IFS= read -r alpha < alpha.txt
IFS= read -r beta < beta.txt
IFS= read -r budget < budget.txt
total=$((alpha + beta))
printf 'fixture total=%d budget=%d\n' "$total" "$budget"
[ "$total" -le "$budget" ]
