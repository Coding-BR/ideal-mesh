// Build-only fixture. This does not implement the Ideal Mesh runtime.
#[unsafe(no_mangle)]
pub extern "C" fn ideal_mesh_abi_smoke_version() -> u32 {
    1
}
