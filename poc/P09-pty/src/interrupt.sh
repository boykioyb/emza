set -eu
stty -echo icanon isig intr '^C'
printf 'INTERRUPT READY\n'
# No SIGINT trap: the test observes an actual signal termination.
exec /bin/sleep 20
