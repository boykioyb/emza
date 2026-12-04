set -eu
stty -echo icanon isig intr '^C'
trap 'printf "\r\nWINCH "; stty size' WINCH
trap 'printf "\r\nINT probe\n"' INT
printf 'READY '; stty size
while :; do
    if IFS= read -r line; then
        printf 'INPUT %s\n' "$line"
    else
        # An interrupted read and terminal EOF both leave read unsuccessful.
        # Keep this fixture available for subsequent input until daemon teardown.
        /bin/sleep 0.02
    fi
done
