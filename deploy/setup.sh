#!/bin/bash
# One-time server setup, safe to run again. Run as root from this directory:
#   sudo ./setup.sh                      installs the services and boggle-deploy
#   sudo ./setup.sh "ssh-ed25519 AAA…"   also lets that key deploy, and nothing else
set -euo pipefail
cd "$(dirname "$0")"

install -m 755 boggle-deploy /usr/local/sbin/boggle-deploy
install -m 644 heist.service getaway.service /etc/systemd/system/
systemctl daemon-reload
systemctl enable heist getaway

if [ -n "${1:-}" ]; then
  id deploy >/dev/null 2>&1 || useradd --create-home --shell /bin/bash deploy
  install -d -o deploy -g deploy -m 700 /home/deploy/.ssh
  echo "restrict,command=\"sudo /usr/local/sbin/boggle-deploy\" $1" >/home/deploy/.ssh/authorized_keys
  chown deploy:deploy /home/deploy/.ssh/authorized_keys
  chmod 600 /home/deploy/.ssh/authorized_keys
  echo 'deploy ALL=(root) NOPASSWD: /usr/local/sbin/boggle-deploy ""' >/etc/sudoers.d/boggle-deploy.tmp
  chmod 440 /etc/sudoers.d/boggle-deploy.tmp
  visudo -cf /etc/sudoers.d/boggle-deploy.tmp
  mv /etc/sudoers.d/boggle-deploy.tmp /etc/sudoers.d/boggle-deploy
fi
