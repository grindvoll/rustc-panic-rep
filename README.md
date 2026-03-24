# Reproduction Project for a Rust Analyzer / rustc Panic

This repository reproduces a `rustc` panic when opened in VS Code with `rust-analyzer` enabled.

Rust version: 1.94.0

Rust Analyzer extension version: 0.3.2836

Host: Ubuntu 24.04 on WSL (Windows Subsystem for Linux)

## Observations

### Trigger: Unused Imports with an Unused Local Variable

See [`lib.rs`](mycrate-derive-core/src/lib.rs) for a minimal trigger.
If warnings for unused imports or unused variables are removed, the panic disappears.

### Rust Versions

The panic occurs on Rust 1.93 and 1.94. Setting the Rust version in `rust-toolchain.toml`
to 1.92 or earlier makes the issue disappear.

Nightly also fails: `rustc 1.96.0-nightly (f66622c7e 2026-03-23)`.

### Multi-Crate Workspace

One apparent condition for triggering this issue is a multi-crate setup like this,
which is common in projects that use proc macros. The core crate depends on the derive crate,
which in turn depends on the crate that implements the macro.

## Operating system

This repository has also been tested on Windows, where no panic occurs.

The panic also does not occur on native Linux.

## Detailed error report

This is the output from `rust-analyzer`:

```
[Error - 10:09:50 AM] Server process exited with code 0.
2026-03-24T10:09:50.960364215+01:00 ERROR FetchBuildDataError: 
thread 'rustc' (999945) panicked at /rustc-dev/4a4ef493e3a1488c6e321570238084b38948f6db/library/alloc/src/vec/mod.rs:2873:36:
slice index starts at 21 but ends at 19
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: core::slice::index::slice_index_fail
   3: <annotate_snippets::renderer::styled_buffer::StyledBuffer>::replace
   4: annotate_snippets::renderer::render::render
   5: <rustc_errors::annotate_snippet_emitter_writer::AnnotateSnippetEmitter>::emit_messages_default
   6: <rustc_errors::annotate_snippet_emitter_writer::AnnotateSnippetEmitter as rustc_errors::emitter::Emitter>::emit_diagnostic
   7: <rustc_errors::json::Diagnostic>::from_errors_diagnostic
   8: <rustc_errors::json::JsonEmitter as rustc_errors::emitter::Emitter>::emit_diagnostic
   9: <rustc_errors::DiagCtxtInner>::emit_diagnostic::{closure#3}
  10: rustc_interface::callbacks::track_diagnostic::<core::option::Option<rustc_span::ErrorGuaranteed>>
  11: <rustc_errors::DiagCtxtInner>::emit_diagnostic
  12: <rustc_errors::DiagCtxtHandle>::emit_diagnostic
  13: <() as rustc_errors::diagnostic::EmissionGuarantee>::emit_producing_guarantee
  14: rustc_middle::lint::lint_level::lint_level_impl
  15: rustc_ast::visit::walk_item_inner::<rustc_ast::ast::ItemKind, rustc_lint::early::EarlyContextAndPass<rustc_lint::BuiltinCombinedEarlyLintPass>>
  16: <rustc_lint::early::EarlyContextAndPass<rustc_lint::BuiltinCombinedEarlyLintPass> as rustc_ast::visit::Visitor>::visit_item
  17: rustc_interface::passes::early_lint_checks
      [... omitted 1 frame ...]
  18: rustc_ast_lowering::lower_to_hir
      [... omitted 2 frames ...]
  19: <rustc_middle::ty::context::TyCtxt>::hir_owner_node
  20: rustc_middle::hir::map::hir_crate_items
      [... omitted 1 frame ...]
  21: rustc_interface::passes::analysis
      [... omitted 1 frame ...]
  22: <rustc_interface::passes::create_and_enter_global_ctxt<core::option::Option<rustc_interface::queries::Linker>, rustc_driver_impl::run_compiler::{closure#0}::{closure#2}>::{closure#2} as core::ops::function::FnOnce<(&rustc_session::session::Session, rustc_middle::ty::context::CurrentGcx, alloc::sync::Arc<rustc_data_structures::jobserver::Proxy>, &std::sync::once_lock::OnceLock<rustc_middle::ty::context::GlobalCtxt>, &rustc_data_structures::sync::worker_local::WorkerLocal<rustc_middle::arena::Arena>, &rustc_data_structures::sync::worker_local::WorkerLocal<rustc_hir::Arena>, rustc_driver_impl::run_compiler::{closure#0}::{closure#2})>>::call_once::{shim:vtable#0}
  23: rustc_interface::interface::run_compiler::<(), rustc_driver_impl::run_compiler::{closure#0}>::{closure#1}
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

error: the compiler unexpectedly panicked. this is a bug.

note: we would appreciate a bug report: https://github.com/rust-lang/rust/issues/new?labels=C-bug%2C+I-ICE%2C+T-compiler&template=ice.md

note: rustc 1.94.0 (4a4ef493e 2026-03-02) running on x86_64-unknown-linux-gnu

note: compiler flags: --crate-type lib -C embed-bitcode=no -C incremental=[REDACTED]

note: some of the compiler flags provided by cargo are hidden

query stack during panic:
#0 [early_lint_checks] perform lints prior to AST lowering
#1 [hir_crate] getting the crate HIR
#2 [opt_hir_owner_nodes] getting HIR owner items in ``
#3 [hir_crate_items] getting HIR crate items
#4 [analysis] running analysis passes on crate `mycrate_derive_core`
end of query stack
error: could not compile `mycrate-derive-core` (lib)

Caused by:
  process didn't exit successfully: `rustc --crate-name mycrate_derive_core --edition=2024 mycrate-derive-core/src/lib.rs --error-format=json --json=diagnostic-rendered-ansi,artifacts,future-incompat --crate-type lib --emit=dep-info,metadata,link -C embed-bitcode=no --check-cfg 'cfg(docsrs,test)' --check-cfg 'cfg(feature, values())' -C metadata=d54aa03ed41761f4 -C extra-filename=-e5e005e29d0465a9 --out-dir /home/btj/dev/rust/compiler-bug/target/rust-analyzer/debug/deps -C incremental=/home/btj/dev/rust/compiler-bug/target/rust-analyzer/debug/incremental -L dependency=/home/btj/dev/rust/compiler-bug/target/rust-analyzer/debug/deps --extern proc_macro2=/home/btj/dev/rust/compiler-bug/target/rust-analyzer/debug/deps/libproc_macro2-e62415215f0dc19c.rmeta --extern quote=/home/btj/dev/rust/compiler-bug/target/rust-analyzer/debug/deps/libquote-c19b37af649aad2b.rmeta --extern syn=/home/btj/dev/rust/compiler-bug/target/rust-analyzer/debug/deps/libsyn-a7de95da006e9bb1.rmeta` (exit status: 101)

```
