/// Image dimensions parser
pub fn get_dimensions(path: &str) -> (u32, u32) {
    match image::image_dimensions(path) {
        Ok((w, h)) => (w, h),
        Err(_) => (1920, 1080), // fallback
    }
}
