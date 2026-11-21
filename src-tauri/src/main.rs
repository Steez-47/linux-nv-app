fn main() {
    // WebKitGTK + NVIDIA proprietary driver on Wayland: the DMA-BUF renderer can
    // produce a blank window. Disable it unless the user explicitly set it.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
    nv_control_lib::run();
}
