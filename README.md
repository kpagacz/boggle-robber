# boggle-robber
Rob Boggle

- `heist`: the solver, port 3000. `build.rs` turns the dictionary
  (`heist/src/rsc/slowa.txt`) into a compact trie, which is compiled in.
- `getaway`: the web frontend, port 8000, behind nginx and Cloudflare.

## Dictionary
`.github/workflows/update-dictionary.yml` checks [sjp.pl](https://sjp.pl/sl/growy/)
every day and commits and deploys a newer dictionary if there is one.
`./update_dictionary.sh` does the same check locally, without committing.

## Deploying
Pushing to `main` runs the tests, builds both apps and deploys them through
`.github/workflows/deploy.yml`. If the new version can't solve a test board,
the server goes back to the previous one.

To deploy by hand, run `./build_and_deploy.sh` (needs `cross` and Docker).

On the server, both apps are systemd services:

    systemctl status heist getaway
    journalctl -u heist -u getaway -f

`deploy/setup.sh` sets up a new server.
