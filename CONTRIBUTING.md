# Contributing to Azogue

Thanks for helping out! Bug reports, ideas, fixes and translations are all welcome.

## Issues and questions

- **Bugs, ideas and questions:** [open an issue](https://github.com/eyverode/azogue/issues/new). For a bug, say what you did, what you expected and what happened, plus your version of Windows and of Azogue.
- If a picture won't open or converts badly, say its format, its size in pixels and the program that made it. Attach it only if it is yours to share.
- **Leave out** private pictures, and check what the names of your folders say about you before you post a screenshot.
- **Vulnerabilities** do not go in an issue. Report them in private, as the [security policy](SECURITY.md) explains.
- English and Spanish are both fine.

Reports from **Linux, screens above 100% scale and folders with tens of thousands of pictures** are especially useful, also when everything works.

## Before you start on code

- For anything small (a bug, a typo, a translation), go ahead and open a pull request.
- For anything large (a new format, a new dependency, a change to how something works), open an issue first. That can save you work on something that might not fit.

## Building and checking

You need stable Rust. These have to pass:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
cargo build --release
```

The website is written in `site/` and built into `docs/`. After changing it, with Node.js:

```sh
node site/build.mjs
```

After adding or updating a dependency, run `python licenses.py`. It rewrites `THIRD-PARTY-LICENSES.txt`, which travels with the program.

## Writing the change

- **The originals are never touched.** Azogue opens them to read. A converted file is a new file, and it never takes the name of one that exists.
- **No network.** Azogue doesn't go online, so a dependency that does won't fit.
- **A picture is not trusted.** A broken or hostile file gives a message and the rest goes on. No `unwrap` on what a file says.
- **The window never waits.** Reading and converting happen outside the drawing thread.
- **Logic goes in `logica.rs` and `convertir.rs`**, with a test beside it. `main.rs` draws.
- **Text people see** is short, in English and Spanish, side by side in the code.
- **Orange is for what is picked.** Nothing else uses it in the app.
- **Movement** respects “reduce motion”.
- **Not accepted:** analytics, ads, accounts, or code and pictures without a license that allows them.

## Pull requests

- **One pull request, one change.** A fix and an unrelated cleanup are two pull requests.
- **Title:** what changes for the person using it, for example "Rotated photos keep their orientation in PDF". The same goes for commit messages, in English.
- **Description:** what was wrong or missing, what changed, what you checked and what you could not check. Add "Fixes #13" when it closes an issue, and a picture before and after for anything you can see.
- If it changes what the README says, change `README.md`. The other eight languages follow it: change the ones you speak and say which are left.

## License

By contributing, you agree that your contribution is licensed under the project's [MIT](LICENSE) license. Add only pictures, sounds and fonts you may share, with their license and author.
