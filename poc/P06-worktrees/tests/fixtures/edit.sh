set -eu
printf '%s\n' "$2" > "$1"
printf 'ready\n' > "$3"
IFS= read -r gate
[ "$gate" = "finish" ]
