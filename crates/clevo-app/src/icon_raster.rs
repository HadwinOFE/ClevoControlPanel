/// Renders the Clevo Control Panel circular blue "C" icon into a pixel buffer.
/// Set `bgr_order = true` for Windows BMP/ICO (`BGRA`), or `false` for `RGBA`.
pub fn render_blue_c_pixels(size: usize, bgr_order: bool) -> Vec<u8> {
    let mut out = vec![0u8; size * size * 4];
    let center = (size as f32 - 1.0) * 0.5;
    let outer_r = size as f32 * 0.455;
    let ring_in = size as f32 * 0.225;
    let ring_out = size as f32 * 0.320;
    let gap_x = size as f32 * 0.06;
    let gap_y = size as f32 * 0.14;

    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= outer_r + 0.8 {
                let edge_alpha = ((outer_r + 0.5 - dist).clamp(0.0, 1.0) * 255.0) as u8;
                let on_ring =
                    (ring_in..=ring_out).contains(&dist) && !(dx > gap_x && dy.abs() < gap_y);
                if on_ring {
                    out[idx] = 255;
                    out[idx + 1] = 255;
                    out[idx + 2] = 255;
                    out[idx + 3] = edge_alpha;
                } else {
                    // Clevo blue (#1C64E1)
                    if bgr_order {
                        out[idx] = 225;
                        out[idx + 1] = 100;
                        out[idx + 2] = 28;
                    } else {
                        out[idx] = 28;
                        out[idx + 1] = 100;
                        out[idx + 2] = 225;
                    }
                    out[idx + 3] = edge_alpha;
                }
            }
        }
    }
    out
}
