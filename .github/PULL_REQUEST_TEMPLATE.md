## Summary

<!-- Briefly describe what this PR changes and why. -->

## Type of change

- [ ] Bug fix
- [ ] Feature
- [ ] Performance / size improvement
- [ ] Documentation / CI / tooling

## Verification checklist

- [ ] `cargo fmt --check`
- [ ] `cargo test --locked`
- [ ] `cargo clippy --locked --all-targets -- -D warnings`
- [ ] `build.py` and `verify.py` (if native code, resources, manifest, or build tooling changed)
- [ ] Preserves zero-network permission boundary and no permanent-delete behavior
- [ ] Tested on an emulator or physical device (describe Android version below, if applicable)
