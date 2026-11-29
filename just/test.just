# Run the unit and documentation tests on this computer, after downloading the models.
[group('test')]
test args="" doc_args="": download_models
  {{ host_cargo }} nextest run --locked --all-targets --target host-tuple {{ args }}
  just test_doc {{ doc_args }}

# Run the documentation tests on this computer.
[group('test')]
test_doc args="":
  {{ host_cargo }} test --locked --doc --target host-tuple {{ args }}

# Generate an LCOV coverage report of the tests.
# cargo-llvm-cov does not resolve the `host-tuple` alias, so it gets the real triple.
[doc("Generate an LCOV coverage report of the tests.")]
[group('test')]
coverage output="lcov.info": download_models
  {{ host_cargo }} llvm-cov nextest --locked --all-targets --target "$(rustc +{{ host_toolchain }} --print host-tuple)" --lcov --output-path {{ output }}
