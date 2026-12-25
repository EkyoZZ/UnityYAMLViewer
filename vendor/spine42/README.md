Based on rusty_spine 0.8.0 from crates.io. See LICENSE and src/c/mod.rs.
The translated runtime uses Rust symbol mangling. Its C helpers and texture
callbacks use a v42_ prefix to isolate them from Spine 3.8 in the same process.
SimpleDrawer allocates XY pairs by coordinate count before writing mesh data.
