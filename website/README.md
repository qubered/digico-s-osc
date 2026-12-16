# Docusaurus reference

This site uses the checked-in maps and the hand-written material in docs and scripts/notes.mjs. Install Node.js 22.20 or newer, npm and Python 3.10 or newer. Run from website/ with the maps and licenses directories alongside it.

```sh
npm ci
npm start
```

For a production build and local tests, run the following.

```sh
npm run build
npm test
npm run serve
```

The build writes static assets to build/. The public site is [on GitHub Pages](https://qubered.github.io/digico-s-osc/). Docusaurus serves it under /digico-s-osc/. The Pages workflow runs after changes to the site, maps, research archive, generators, licences or workflow on main. It builds and tests before uploading only website/build. No bridge or backend is deployed.

## Updating the reference

1. Refresh maps from the repository root using tools/rebuild.sh --write if the pinned protocol sources changed.
2. Edit guides under docs/, parameter explanations under scripts/notes.mjs and the templates in scripts/generate.mjs.
3. From the repository root run `python3 tools/catalogue.py --write` to refresh the GitHub catalogue. In website/ regenerate with npm run generate. Generated routes, session pages, sidebar data and downloads are ignored by Git. The generator replaces its own directories. Do not hand-edit them.
4. Build and test. Tests check the built pages and session anchors, compare downloads byte for byte, execute code samples and exercise the Python probe with a loopback-only responder.
5. Review the production route index, protocol filters, fader bytes and mobile layout. Recheck unverified assumptions against desk captures before revising the evidence labels.

The browser has no console connection. The downloadable reader sends only one named fader query to a user-specified IPv4 host. UDP tests use localhost exclusively.
