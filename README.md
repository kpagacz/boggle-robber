# boggle-robber
Rob Boggle

- `heist`: the solver, port 3000. The dictionary (`heist/src/rsc/slowa.txt`) is compiled in.
- `getaway`: the web frontend, port 8000, behind nginx and Cloudflare.

## Deploying
Pushing to `main` runs the tests, builds both apps and deploys them through
`.github/workflows/deploy.yml`. If the new version can't solve a test board,
the server goes back to the previous one.

To deploy by hand, run `./build_and_deploy.sh` (needs `cross` and Docker).

On the server, both apps are systemd services:

    systemctl status heist getaway
    journalctl -u heist -u getaway -f

`deploy/setup.sh` sets up a new server.
