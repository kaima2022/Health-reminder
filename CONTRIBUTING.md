# Contributing

Thanks for helping improve Health Reminder. To keep maintenance predictable, please keep pull requests focused and easy to verify.

## Pull Request Scope

- Keep one pull request focused on one behavior change.
- Do not include unrelated formatting, lockfile, generated-file, or dependency churn.
- If a lockfile changes, explain which dependency command caused it.
- Include the user-facing impact and the tests you ran.

## Testing Expectations

Use the smallest test set that matches the change:

- Frontend or UI changes: run `npm run build`.
- Reminder window behavior: install the test browser once with `npx playwright install chromium --only-shell`, then run `npm test`.
- Rust backend changes: run `cd src-tauri && cargo check`.
- Scheduler, pause, idle, or lock-screen changes: run `cd src-tauri && cargo test`.
- Release or updater changes: verify the generated release assets and `latest.json`.

Also mention any manual checks that matter, such as floating-window behavior, lock-screen behavior, custom sounds, custom lock-screen background images, and update checks.

## Tauri Security Notes

Be careful with Content Security Policy changes. The app uses Tauri APIs and local asset loading:

- `convertFileSrc(...)` requires the CSP to allow `asset:` and `http://asset.localhost` for image/media sources.
- Tauri IPC may require `ipc:` and `http://ipc.localhost`.
- Custom lock-screen backgrounds depend on local asset loading.

A CSP change that only allows `'self'` can look safer but still break existing desktop features.

## Versioning Policy

Follow the [project versioning policy](./docs/VERSION_GUIDE.md#version-number-policy).

- `MAJOR` for incompatible config/data or platform changes.
- `MINOR` for substantial new capabilities.
- `PATCH` for small additions to existing features, bug fixes, reliability fixes, release fixes, and polish.

Documentation-only changes do not need a new app version or release tag. Never reuse an existing release tag; if a released build is wrong, publish a new patch version.

Before tagging a release, update the version files listed in `docs/VERSION_GUIDE.md`, update the changelog, run the relevant checks, and verify the release artifacts after GitHub Actions finishes.
