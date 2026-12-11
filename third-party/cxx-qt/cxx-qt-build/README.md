# CXX-Qt desktop build helper

The Qt workspace uses the pinned 0.7.3 build helper to register generated
bridges and QML. On MSVC, `cc::Build::compile` already emits the Cargo
static-library directive. This copy omits the duplicate GNU `-l` argument on
that target. GNU linkers retain the original archive ordering.

On update, compare the upstream crate archive and the `src/lib.rs` link step
against the [import record](provenance.json). Return to the registry package
when the upstream version used by the Qt workspace handles both linkers.
Verify the locked desktop build and its QML registration on Ubuntu and Windows.
