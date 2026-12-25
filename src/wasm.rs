#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    #[link_name = "fill_rect"]
    fn host_fill_rect(x: i32, y: i32, w: i32, h: i32, rgb: i32);

    #[link_name = "draw_text"]
    fn host_draw_text(x: i32, y: i32, ptr: *const u8, len: i32, rgb: i32);
}

/// Encode une couleur `(r, g, b)` au format `0x00RRGGBB`.
#[inline]
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

/// Remplit un rectangle dans le viewport du Plan.
#[inline]
pub fn fill_rect(x: i32, y: i32, w: i32, h: i32, color: u32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        host_fill_rect(x, y, w, h, color as i32);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (x, y, w, h, color);
}

/// Dessine une chaîne UTF-8 (police bitmap 8x8 de l'hôte) aux coordonnées `(x, y)`.
#[inline]
pub fn draw_text(x: i32, y: i32, text: &str, color: u32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        host_draw_text(x, y, text.as_ptr(), text.len() as i32, color as i32);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (x, y, text, color);
}

/// Codes clavier standards pour la fonction exportée `on_key(code: i32)`.
pub mod key {
    pub const ENTER: i32 = 10;
    pub const ESCAPE: i32 = 27;
    pub const BACKSPACE: i32 = 8;
    pub const UP: i32 = 0x100;
    pub const DOWN: i32 = 0x101;
    pub const LEFT: i32 = 0x102;
    pub const RIGHT: i32 = 0x103;
}
