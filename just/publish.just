# The package is verified on this computer, because its users build it without the ESP configuration.
# Package and publish the crate to crates.io.
[group('publish')]
publish args="":
  {{ host_cargo }} publish --locked --target host-tuple {{ args }}
