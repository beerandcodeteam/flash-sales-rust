#!/usr/bin/env bash
# Runs on the server, from the deploy workflow, once the release is unpacked:
#   bash /var/www/flash-sales-rust/releases/<sha>/deploy/activate.sh <sha>
set -euo pipefail
umask 002

app=flash-sales-rust
root=/var/www/$app
release=$root/releases/$1
previous=$(readlink "$root/current" || true)
log=$root/shared/deploy.log
touch "$log" && chmod 640 "$log"
echo "== $(date -Is) release $1" >>"$log"

# Command output can carry credentials (DB errors echo the user), and the workflow log is public:
# keep it on the server and print only which step failed.
run() {
    local step=$1
    shift
    if ! "$@" >>"$log" 2>&1; then
        echo "flash-sales-rust: $step failed, details in $log on the server" >&2
        exit 1
    fi
}

cd "$release"
ln -sfn "$root/shared/.env" .env
rm -rf storage
ln -sfn "$root/shared/storage" storage
mkdir -p storage/app storage/logs

run migrate ./flash-sales-rust migrate --force
# The seeder recreates event 1 with the default stock, so only the first deploy runs it.
if [ -z "$previous" ]; then
    run seed ./flash-sales-rust db:seed --force
fi

ln -sfn "$release" "$root/current.next"
mv -Tf "$root/current.next" "$root/current"
sudo systemctl restart "$app"

for _ in $(seq 30); do
    if curl -fsS -o /dev/null -H "Host: rust.bcode.live" "http://127.0.0.1:8001/up"; then
        ls -1dt "$root"/releases/*/ | tail -n +6 | xargs -r rm -rf
        echo "$app: release $1 live"
        exit 0
    fi
    sleep 1
done

echo "$app: /up did not answer, rolling back (journalctl -u $app on the server)" >&2
if [ -n "$previous" ]; then
    ln -sfn "$previous" "$root/current.next"
    mv -Tf "$root/current.next" "$root/current"
    sudo systemctl restart "$app"
fi
exit 1
