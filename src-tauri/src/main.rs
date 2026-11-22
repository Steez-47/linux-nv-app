fn main() {
    // Allow hardware DMA-BUF rendering by default on modern WebKitGTK + NVIDIA Wayland
    // (disabling DMA-BUF forces slow CPU readback on every frame). Users on older drivers
    // who experience a blank window can set `NV_CONTROL_DISABLE_DMABUF=1` or
    // `WEBKIT_DISABLE_DMABUF_RENDERER=1`.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
        && std::env::var("NV_CONTROL_DISABLE_DMABUF")
            .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE"))
            .unwrap_or(false)
    {
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
    nv_control_lib::run();
}
