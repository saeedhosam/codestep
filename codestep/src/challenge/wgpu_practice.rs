//! Authored transfer exercises for the bundled Graphics with wgpu course.

use super::{ChallengeKind, ChallengeSpec};

pub(super) static WGPU_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        "wgpu_w1e03_resize_extent",
        "w1e03",
        "Clamp window resize extents for surface configuration",
        "Implement fn clamp_surface_extent(width: u32, height: u32, max_dim: u32) -> Option<(u32, u32)>. Return None if width, height, or max_dim is 0 (such as when a desktop window is minimized). Otherwise clamp both dimensions to at most max_dim and return Some((clamped_width, clamped_height)).",
        example("clamp_surface_extent(1280, 720, 4096)", "Some((1280, 720))"),
        "Check for any zero input first and return None; then use .min(max_dim) on both width and height.",
        r##"fn clamp_surface_extent(width: u32, height: u32, max_dim: u32) -> Option<(u32, u32)> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn clamp_surface_extent(width: u32, height: u32, max_dim: u32) -> Option<(u32, u32)> {
    if width == 0 || height == 0 || max_dim == 0 {
        return None;
    }
    Some((width.min(max_dim), height.min(max_dim)))
}
"##,
        [
            "assert_eq!(clamp_surface_extent(1280, 720, 4096), Some((1280, 720)));",
            "assert_eq!(clamp_surface_extent(6000, 3000, 4096), Some((4096, 3000)));",
            "assert_eq!(clamp_surface_extent(0, 720, 4096), None);",
            "assert_eq!(clamp_surface_extent(800, 0, 4096), None);",
            "assert_eq!(clamp_surface_extent(800, 400, 0), None);",
        ],
    ),
    practice!(
        "wgpu_w1e04_srgb_format_picker",
        "w1e04",
        "Select preferred sRGB surface format",
        r##"Implement fn pick_surface_format<'a>(formats: &[&'a str]) -> Option<&'a str>. Return the first format name ending with "Srgb" if one exists; otherwise fall back to the first format in the slice, or None if formats is empty."##,
        example(
            "pick_surface_format(&[\"Bgra8Unorm\", \"Bgra8UnormSrgb\"])",
            "Some(\"Bgra8UnormSrgb\")"
        ),
        "Iterate over formats with .iter().copied().find(|f| f.ends_with(\"Srgb\")), then fall back with .or_else(|| formats.first().copied()).",
        r##"fn pick_surface_format<'a>(formats: &[&'a str]) -> Option<&'a str> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn pick_surface_format<'a>(formats: &[&'a str]) -> Option<&'a str> {
    formats
        .iter()
        .copied()
        .find(|fmt| fmt.ends_with("Srgb"))
        .or_else(|| formats.first().copied())
}
"##,
        [
            r##"assert_eq!(pick_surface_format(&["Bgra8Unorm", "Bgra8UnormSrgb"]), Some("Bgra8UnormSrgb"));"##,
            r##"assert_eq!(pick_surface_format(&["Rgba8UnormSrgb", "Bgra8UnormSrgb"]), Some("Rgba8UnormSrgb"));"##,
            r##"assert_eq!(pick_surface_format(&["Rgba16Float", "Bgra8Unorm"]), Some("Rgba16Float"));"##,
            "assert_eq!(pick_surface_format(&[]), None);",
        ],
    ),
    practice!(
        "wgpu_w2e01_pixel_to_ndc",
        "w2e01",
        "Convert pixel coordinates to clip-space NDC",
        "Implement `fn pixel_to_ndc(px: f32, py: f32, width: f32, height: f32) -> (f32, f32)`.",
        rules["Map screen coordinates where (0.0, 0.0) is top-left and (width, height) is bottom-right into WGSL clip-space NDC where X spans [-1.0, 1.0] left-to-right and Y spans [1.0, -1.0] top-to-bottom. Return (0.0, 0.0) if width <= 0.0, height <= 0.0, or any input is non-finite."],
        example("pixel_to_ndc(400.0, 300.0, 800.0, 600.0)", "(0.0, 0.0)"),
        "Guard finite inputs and positive dimensions first, then compute (px / width) * 2.0 - 1.0 for X and 1.0 - (py / height) * 2.0 for Y.",
        r##"fn pixel_to_ndc(px: f32, py: f32, width: f32, height: f32) -> (f32, f32) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn pixel_to_ndc(px: f32, py: f32, width: f32, height: f32) -> (f32, f32) {
    if !px.is_finite() || !py.is_finite() || !width.is_finite() || !height.is_finite() {
        return (0.0, 0.0);
    }
    if width <= 0.0 || height <= 0.0 {
        return (0.0, 0.0);
    }
    let ndc_x = (px / width) * 2.0 - 1.0;
    let ndc_y = 1.0 - (py / height) * 2.0;
    (ndc_x, ndc_y)
}
"##,
        [
            "assert_eq!(pixel_to_ndc(400.0, 300.0, 800.0, 600.0), (0.0, 0.0));",
            "assert_eq!(pixel_to_ndc(0.0, 0.0, 800.0, 600.0), (-1.0, 1.0));",
            "assert_eq!(pixel_to_ndc(800.0, 600.0, 800.0, 600.0), (1.0, -1.0));",
            "assert_eq!(pixel_to_ndc(100.0, 100.0, 0.0, 600.0), (0.0, 0.0));",
            "assert_eq!(pixel_to_ndc(f32::NAN, 100.0, 800.0, 600.0), (0.0, 0.0));",
        ],
    ),
    practice!(
        "wgpu_w2e02_color_target_blend",
        "w2e02",
        "Apply REPLACE vs alpha blend on a color target",
        "Implement `fn blend_color_target(src: [f32; 4], dst: [f32; 4], replace: bool) -> [f32; 4]`.",
        rules["When replace is true (matching BlendState::REPLACE), return src unchanged. When replace is false, return standard alpha blending: rgb = src_rgb * src_a + dst_rgb * (1.0 - src_a) and a = src_a + dst_a * (1.0 - src_a)."],
        example(
            "blend_color_target([0.2, 0.8, 0.9, 0.5], [1.0, 0.0, 0.0, 1.0], true)",
            "[0.2, 0.8, 0.9, 0.5]"
        ),
        "Branch on replace first; for alpha blending, compute inv_a = 1.0 - src[3] and blend each RGB channel plus alpha.",
        r##"fn blend_color_target(src: [f32; 4], dst: [f32; 4], replace: bool) -> [f32; 4] {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn blend_color_target(src: [f32; 4], dst: [f32; 4], replace: bool) -> [f32; 4] {
    if replace {
        return src;
    }
    let src_a = src[3];
    let inv_a = 1.0 - src_a;
    [
        src[0] * src_a + dst[0] * inv_a,
        src[1] * src_a + dst[1] * inv_a,
        src[2] * src_a + dst[2] * inv_a,
        src_a + dst[3] * inv_a,
    ]
}
"##,
        [
            "assert_eq!(blend_color_target([0.2, 0.8, 0.9, 0.5], [1.0, 0.0, 0.0, 1.0], true), [0.2, 0.8, 0.9, 0.5]);",
            "assert_eq!(blend_color_target([0.0, 1.0, 0.0, 0.5], [1.0, 0.0, 0.0, 1.0], false), [0.5, 0.5, 0.0, 1.0]);",
            "assert_eq!(blend_color_target([0.4, 0.6, 0.8, 0.0], [0.1, 0.2, 0.3, 0.5], false), [0.1, 0.2, 0.3, 0.5]);",
        ],
    ),
    practice!(
        "wgpu_w2e03_barycentric_rgb",
        "w2e03",
        "Interpolate vertex RGB with barycentric weights",
        "Implement `fn barycentric_rgb(weights: [f32; 3], colors: [[f32; 3]; 3]) -> [f32; 3]`.",
        rules["Compute the weighted sum of the three vertex RGB colors across each channel (red, green, blue), matching hardware barycentric interpolation across a triangle."],
        example(
            "weights = [1.0, 0.0, 0.0]; colors = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]",
            "[1.0, 0.0, 0.0]"
        ),
        "For each channel index i in 0..3, return weights[0] * colors[0][i] + weights[1] * colors[1][i] + weights[2] * colors[2][i].",
        r##"fn barycentric_rgb(weights: [f32; 3], colors: [[f32; 3]; 3]) -> [f32; 3] {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn barycentric_rgb(weights: [f32; 3], colors: [[f32; 3]; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for ch in 0..3 {
        out[ch] = weights[0] * colors[0][ch]
            + weights[1] * colors[1][ch]
            + weights[2] * colors[2][ch];
    }
    out
}
"##,
        [
            "let c = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]; assert_eq!(barycentric_rgb([1.0, 0.0, 0.0], c), [1.0, 0.0, 0.0]);",
            "let c = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]; assert_eq!(barycentric_rgb([0.5, 0.5, 0.0], c), [0.5, 0.5, 0.0]);",
            "let c = [[0.0, 0.8, 0.9], [1.0, 0.6, 0.1], [0.5, 0.4, 1.0]]; let out = barycentric_rgb([0.25, 0.5, 0.25], c); assert!((out[0] - 0.625).abs() < 1e-6 && (out[1] - 0.6).abs() < 1e-6 && (out[2] - 0.525).abs() < 1e-6);",
        ],
    ),
    practice!(
        "wgpu_w2e04_scanline_mix",
        "w2e04",
        "Evaluate smoothstep scanline blend factor",
        "Implement `fn scanline_color(base: [f32; 3], hud: [f32; 3], dist: f32, edge0: f32, edge1: f32) -> [f32; 3]`.",
        rules["Compute a smoothstep-shaped blend curve where t = ((dist - edge0) / (edge1 - edge0)).clamp(0.0, 1.0) and smooth = t * t * (3.0 - 2.0 * t) (for this Rust helper only, if edge1 <= edge0, smooth is 1.0 when dist >= edge1 else 0.0). Let mask = 1.0 - smooth, then return mix(base, hud, mask) channel-wise."],
        example(
            "scanline_color([0.0, 0.0, 0.0], [0.2, 0.8, 1.0], 0.05, 0.12, 0.28)",
            "[0.2, 0.8, 1.0]"
        ),
        "Compute the clamped parameter t, evaluate t * t * (3.0 - 2.0 * t), invert to mask = 1.0 - smooth, and linearly interpolate base[i] + (hud[i] - base[i]) * mask.",
        r##"fn scanline_color(
    base: [f32; 3],
    hud: [f32; 3],
    dist: f32,
    edge0: f32,
    edge1: f32,
) -> [f32; 3] {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn scanline_color(
    base: [f32; 3],
    hud: [f32; 3],
    dist: f32,
    edge0: f32,
    edge1: f32,
) -> [f32; 3] {
    let smooth = if edge1 <= edge0 {
        if dist >= edge1 { 1.0 } else { 0.0 }
    } else {
        let t = ((dist - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let mask = 1.0 - smooth;
    [
        base[0] + (hud[0] - base[0]) * mask,
        base[1] + (hud[1] - base[1]) * mask,
        base[2] + (hud[2] - base[2]) * mask,
    ]
}
"##,
        [
            "assert_eq!(scanline_color([0.0, 0.0, 0.0], [0.2, 0.8, 1.0], 0.05, 0.12, 0.28), [0.2, 0.8, 1.0]);",
            "assert_eq!(scanline_color([0.1, 0.2, 0.3], [0.2, 0.8, 1.0], 0.40, 0.12, 0.28), [0.1, 0.2, 0.3]);",
            "let out = scanline_color([0.0, 0.0, 0.0], [1.0, 0.6, 0.2], 0.20, 0.12, 0.28); assert!((out[0] - 0.5).abs() < 1e-6 && (out[1] - 0.3).abs() < 1e-6 && (out[2] - 0.1).abs() < 1e-6);",
            "let out = scanline_color([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.16, 0.12, 0.28); assert!((out[0] - 0.84375).abs() < 1e-6);",
        ],
    ),
    practice!(
        "wgpu_w3e01_challenge_vertex_offsets",
        "w3e01",
        "Compute vertex attribute byte offsets and stride",
        "Implement `fn vertex_layout_offsets(field_sizes: &[u32]) -> (u32, Vec<u32>)`.",
        rules["Given the byte size of each consecutive field in a tightly packed #[repr(C)] vertex struct (for example &[12, 12, 8] for pos, color, uv), return (total_stride, offsets) where offsets[i] is the starting byte offset of field i."],
        example("vertex_layout_offsets(&[12, 12])", "(24, vec![0, 12])"),
        "Maintain a running byte total starting at 0, push it before adding each field size, and return (running_total, offsets).",
        r##"fn vertex_layout_offsets(field_sizes: &[u32]) -> (u32, Vec<u32>) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn vertex_layout_offsets(field_sizes: &[u32]) -> (u32, Vec<u32>) {
    let mut offsets = Vec::with_capacity(field_sizes.len());
    let mut stride = 0u32;
    for &size in field_sizes {
        offsets.push(stride);
        stride += size;
    }
    (stride, offsets)
}",
        [
            "assert_eq!(vertex_layout_offsets(&[12, 12]), (24, vec![0, 12]));",
            "assert_eq!(vertex_layout_offsets(&[12, 12, 8]), (32, vec![0, 12, 24]));",
            "assert_eq!(vertex_layout_offsets(&[]), (0, vec![]));",
            "assert_eq!(vertex_layout_offsets(&[16]), (16, vec![0]));",
        ],
    ),
    practice!(
        "wgpu_w3e02_challenge_polygon_indices",
        "w3e02",
        "Generate triangle fan indices for a polygon",
        "Implement fn polygon_fan_indices(sides: u16) -> Vec<u16>. Assume vertex 0 is the center hub and vertices 1..=sides sit around the perimeter in order. Return u16 triangle indices winding [0, i + 1, next] for each slice i in 0..sides (wrapping next back to 1 on the final slice). Return an empty Vec if sides < 3.",
        example("polygon_fan_indices(2)", "[]"),
        "Guard sides < 3 first, then loop i in 0..sides and pick next = if i + 1 < sides { i + 2 } else { 1 }.",
        r##"fn polygon_fan_indices(sides: u16) -> Vec<u16> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn polygon_fan_indices(sides: u16) -> Vec<u16> {
    if sides < 3 {
        return Vec::new();
    }
    let mut indices = Vec::with_capacity((sides as usize) * 3);
    for i in 0..sides {
        let next = if i + 1 < sides { i + 2 } else { 1 };
        indices.extend_from_slice(&[0, i + 1, next]);
    }
    indices
}",
        [
            "assert!(polygon_fan_indices(2).is_empty());",
            "assert_eq!(polygon_fan_indices(3), vec![0, 1, 2, 0, 2, 3, 0, 3, 1]);",
            "assert_eq!(polygon_fan_indices(4), vec![0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 1]);",
            "assert_eq!(polygon_fan_indices(6).len(), 18);",
        ],
    ),
    practice!(
        "wgpu_w3e03_challenge_grid_cell_indices",
        "w3e03",
        "Compute two-triangle indices for a grid cell",
        "Implement `fn grid_cell_indices(col: u16, row: u16, cols: u16) -> [u16; 6]`.",
        rules["In a procedural grid with (cols + 1) vertices per row stored in row-major order, return the 6 indices [tl, bl, tr, tr, bl, br] forming the two counter-clockwise triangles of cell (col, row). The stride and all six indices fit in u16."],
        example("grid_cell_indices(0, 0, 2)", "[0, 3, 1, 1, 3, 4]"),
        "Compute stride = cols + 1, tl = row * stride + col, tr = tl + 1, bl = tl + stride, and br = bl + 1.",
        r##"fn grid_cell_indices(col: u16, row: u16, cols: u16) -> [u16; 6] {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn grid_cell_indices(col: u16, row: u16, cols: u16) -> [u16; 6] {
    let stride = cols + 1;
    let tl = row * stride + col;
    let tr = tl + 1;
    let bl = tl + stride;
    let br = bl + 1;
    [tl, bl, tr, tr, bl, br]
}",
        [
            "assert_eq!(grid_cell_indices(0, 0, 2), [0, 3, 1, 1, 3, 4]);",
            "assert_eq!(grid_cell_indices(1, 0, 2), [1, 4, 2, 2, 4, 5]);",
            "assert_eq!(grid_cell_indices(1, 1, 4), [6, 11, 7, 7, 11, 12]);",
        ],
    ),
    practice!(
        "wgpu_w4e01_challenge_uniform_align16",
        "w4e01",
        "Pad uniform buffer sizes to 16-byte alignment",
        "Implement `fn align_uniform_size(byte_len: usize) -> usize`.",
        rules["WGSL uniform buffers require 16-byte alignment for vec4 fields and struct tails. Return byte_len rounded up to the nearest multiple of 16 (returning 0 when byte_len is 0). Inputs are at most usize::MAX - 15."],
        example("align_uniform_size(0)", "0"),
        "Use (byte_len + 15) & !15 or div_ceil(16) * 16; notice both map 0 to 0.",
        r##"fn align_uniform_size(byte_len: usize) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn align_uniform_size(byte_len: usize) -> usize {
    byte_len.div_ceil(16) * 16
}",
        [
            "assert_eq!(align_uniform_size(0), 0);",
            "assert_eq!(align_uniform_size(8), 16);",
            "assert_eq!(align_uniform_size(16), 16);",
            "assert_eq!(align_uniform_size(20), 32);",
            "assert_eq!(align_uniform_size(48), 48);",
        ],
    ),
    practice!(
        "wgpu_w4e02_challenge_checkerboard_rgba",
        "w4e02",
        "Generate RGBA8 checkerboard texels on CPU",
        "Implement fn checkerboard_rgba(size: u32, tile: u32, light: [u8; 4], dark: [u8; 4]) -> Vec<u8>. Build a size x size RGBA8 pixel buffer in row-major order (y outer, x inner). Use light when ((x / tile) + (y / tile)) % 2 == 0 and dark otherwise. Return empty Vec if size == 0 or tile == 0.",
        example("checkerboard_rgba(0, 4, [1; 4], [0; 4])", "[]"),
        "Check size == 0 || tile == 0 first, then iterate y in 0..size and x in 0..size pushing 4 bytes per texel.",
        r##"fn checkerboard_rgba(size: u32, tile: u32, light: [u8; 4], dark: [u8; 4]) -> Vec<u8> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn checkerboard_rgba(size: u32, tile: u32, light: [u8; 4], dark: [u8; 4]) -> Vec<u8> {
    if size == 0 || tile == 0 {
        return Vec::new();
    }
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let even = ((x / tile) + (y / tile)) % 2 == 0;
            pixels.extend_from_slice(if even { &light } else { &dark });
        }
    }
    pixels
}",
        [
            "assert!(checkerboard_rgba(0, 4, [1; 4], [0; 4]).is_empty());",
            "assert!(checkerboard_rgba(4, 0, [1; 4], [0; 4]).is_empty());",
            "let px = checkerboard_rgba(2, 1, [255, 0, 0, 255], [0, 0, 255, 255]);\nassert_eq!(px, vec![255, 0, 0, 255, 0, 0, 255, 255, 0, 0, 255, 255, 255, 0, 0, 255]);",
            "let px = checkerboard_rgba(4, 2, [10, 20, 30, 40], [1, 2, 3, 4]);\nassert_eq!(px.len(), 64);\nassert_eq!(&px[0..8], &[10, 20, 30, 40, 10, 20, 30, 40]);",
        ],
    ),
    practice!(
        "wgpu_w4e03_challenge_alpha_over",
        "w4e03",
        "Compute straight alpha-over RGB blending",
        "Implement `fn alpha_over(src: [f32; 4], dst: [f32; 3]) -> [f32; 3]`.",
        rules["Given straight-alpha RGBA source color src and opaque RGB destination dst, compute src.rgb * a + dst.rgb * (1.0 - a) where a is src[3].clamp(0.0, 1.0), and clamp each output channel to [0.0, 1.0]."],
        example(
            "alpha_over([1.0, 0.5, 0.0, 1.0], [0.1, 0.2, 0.3])",
            "[1.0, 0.5, 0.0]"
        ),
        "Clamp src[3] to [0.0, 1.0], compute inv = 1.0 - a, and blend each of the three RGB channels identically.",
        r##"fn alpha_over(src: [f32; 4], dst: [f32; 3]) -> [f32; 3] {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn alpha_over(src: [f32; 4], dst: [f32; 3]) -> [f32; 3] {
    let a = src[3].clamp(0.0, 1.0);
    let inv = 1.0 - a;
    [
        (src[0] * a + dst[0] * inv).clamp(0.0, 1.0),
        (src[1] * a + dst[1] * inv).clamp(0.0, 1.0),
        (src[2] * a + dst[2] * inv).clamp(0.0, 1.0),
    ]
}",
        [
            "assert_eq!(alpha_over([1.0, 0.5, 0.0, 1.0], [0.1, 0.2, 0.3]), [1.0, 0.5, 0.0]);",
            "assert_eq!(alpha_over([1.0, 0.5, 0.0, 0.0], [0.1, 0.2, 0.3]), [0.1, 0.2, 0.3]);",
            "let out = alpha_over([1.0, 0.0, 0.5, 0.25], [0.0, 0.8, 0.0]);\nassert!((out[0] - 0.25).abs() < 1e-6);\nassert!((out[1] - 0.60).abs() < 1e-6);\nassert!((out[2] - 0.125).abs() < 1e-6);",
        ],
    ),
    practice!(
        "wgpu_w5e01_challenge_surface_normal",
        "w5e01",
        "Compute normalized CCW triangle surface normal",
        "Implement `fn surface_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3]`.",
        rules["Compute edge vectors ab = b - a and ac = c - a, take their cross product ab x ac, and return the unit-length normal vector. If the triangle is degenerate (length <= 1e-6), return [0.0, 0.0, 0.0]."],
        example(
            "surface_normal([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])",
            "[0.0, 0.0, 1.0]"
        ),
        "Compute ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]] and ac = c - a, take the 3D cross product, then divide each component by the vector length when len > 1e-6.",
        r##"fn surface_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn surface_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let cross = [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ];
    let len = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    if len > 1e-6 {
        [cross[0] / len, cross[1] / len, cross[2] / len]
    } else {
        [0.0, 0.0, 0.0]
    }
}"##,
        [
            "let n = surface_normal([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);\nassert!((n[0]).abs() < 1e-5 && (n[1]).abs() < 1e-5 && (n[2] - 1.0).abs() < 1e-5);",
            "let n = surface_normal([0.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]);\nassert!((n[0] - 1.0).abs() < 1e-5 && n[1].abs() < 1e-5 && n[2].abs() < 1e-5);",
            "let n = surface_normal([1.0, 1.0, 1.0], [2.0, 2.0, 2.0], [3.0, 3.0, 3.0]);\nassert_eq!(n, [0.0, 0.0, 0.0]);",
        ],
    ),
    practice!(
        "wgpu_w5e03_challenge_webgpu_depth_ndc",
        "w5e03",
        "Map right-handed view Z to WebGPU [0, 1] depth",
        "Implement `fn project_depth_ndc(z_view: f32, z_near: f32, z_far: f32) -> f32`.",
        rules["In right-handed view space, points in front of the camera have negative z_view (near plane at -z_near, far plane at -z_far). Using WebGPU's [0, 1] perspective matrix entries c22 = z_far / (z_near - z_far) and c32 = (z_near * z_far) / (z_near - z_far), compute z_clip = c22 * z_view + c32 and w_clip = -z_view, and return z_clip / w_clip."],
        example("project_depth_ndc(-0.1, 0.1, 100.0)", "0.0"),
        "Evaluate c22 and c32 from z_near and z_far, compute z_clip and w_clip = -z_view, then divide z_clip by w_clip.",
        r##"fn project_depth_ndc(z_view: f32, z_near: f32, z_far: f32) -> f32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn project_depth_ndc(z_view: f32, z_near: f32, z_far: f32) -> f32 {
    let nf = 1.0 / (z_near - z_far);
    let c22 = z_far * nf;
    let c32 = z_near * z_far * nf;
    let z_clip = c22 * z_view + c32;
    let w_clip = -z_view;
    z_clip / w_clip
}"##,
        [
            "assert!((project_depth_ndc(-0.1, 0.1, 100.0) - 0.0).abs() < 1e-6);",
            "assert!((project_depth_ndc(-100.0, 0.1, 100.0) - 1.0).abs() < 1e-5);",
            "let mid = project_depth_ndc(-1.0, 0.5, 5.0);\nassert!(mid > 0.0 && mid < 1.0);\nassert!((mid - (5.0 / 9.0)).abs() < 1e-5);",
        ],
    ),
    practice!(
        "wgpu_w5e04_challenge_orbit_eye",
        "w5e04",
        "Compute spherical orbit camera eye position",
        "Implement `fn orbit_eye(target: [f32; 3], yaw: f32, pitch: f32, distance: f32) -> [f32; 3]`.",
        rules["Clamp pitch to [-1.45, 1.45] and distance to >= 0.5, then return [target[0] + d * cp * yaw.cos(), target[1] + d * p.sin(), target[2] + d * cp * yaw.sin()] where p is clamped pitch, cp = p.cos(), and d is clamped distance."],
        example(
            "orbit_eye([0.0, 0.0, 0.0], 0.0, 0.0, 4.0)",
            "[4.0, 0.0, 0.0]"
        ),
        "Clamp pitch and distance first, compute cp = p.cos(), then add the spherical offsets to each component of target.",
        r##"fn orbit_eye(target: [f32; 3], yaw: f32, pitch: f32, distance: f32) -> [f32; 3] {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn orbit_eye(target: [f32; 3], yaw: f32, pitch: f32, distance: f32) -> [f32; 3] {
    let p = pitch.clamp(-1.45, 1.45);
    let d = distance.max(0.5);
    let cp = p.cos();
    [
        target[0] + d * cp * yaw.cos(),
        target[1] + d * p.sin(),
        target[2] + d * cp * yaw.sin(),
    ]
}"##,
        [
            "let e = orbit_eye([0.0, 0.0, 0.0], 0.0, 0.0, 4.0);\nassert!((e[0] - 4.0).abs() < 1e-5 && e[1].abs() < 1e-5 && e[2].abs() < 1e-5);",
            "let e = orbit_eye([1.0, 2.0, -1.0], std::f32::consts::FRAC_PI_2, 0.0, 3.0);\nassert!((e[0] - 1.0).abs() < 1e-5 && (e[1] - 2.0).abs() < 1e-5 && (e[2] - 2.0).abs() < 1e-5);",
            "let clamped = orbit_eye([0.0, 0.0, 0.0], 0.0, 3.0, 0.1);\nlet dx = clamped[0]; let dy = clamped[1]; let dz = clamped[2];\nlet dist = (dx * dx + dy * dy + dz * dz).sqrt();\nassert!((dist - 0.5).abs() < 1e-5 && (dy - 0.5 * 1.45_f32.sin()).abs() < 1e-5);",
        ],
    ),
    practice!(
        "wgpu_w6e01_challenge_lambert_diffuse",
        "w6e01",
        "Evaluate Lambertian diffuse plus ambient factor",
        "Implement `fn lambert_factor(normal: [f32; 3], light_dir: [f32; 3], ambient: f32) -> f32`.",
        rules["Normalize both normal and light_dir (treating zero-length vectors as [0.0, 0.0, 0.0]), compute diffuse = dot(n, l).max(0.0), and return (ambient + diffuse).clamp(0.0, 1.0)."],
        example(
            "lambert_factor([0.0, 3.0, 0.0], [0.0, 5.0, 0.0], 0.1)",
            "1.0"
        ),
        "Write a small normalize helper, compute the dot product of the normalized vectors clamped at 0.0, add ambient, and clamp the final result to [0.0, 1.0].",
        r##"fn lambert_factor(normal: [f32; 3], light_dir: [f32; 3], ambient: f32) -> f32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn lambert_factor(normal: [f32; 3], light_dir: [f32; 3], ambient: f32) -> f32 {
    let norm = |v: [f32; 3]| -> [f32; 3] {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if len > 1e-6 {
            [v[0] / len, v[1] / len, v[2] / len]
        } else {
            [0.0, 0.0, 0.0]
        }
    };
    let n = norm(normal);
    let l = norm(light_dir);
    let diff = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0);
    (ambient + diff).clamp(0.0, 1.0)
}"##,
        [
            "assert!((lambert_factor([0.0, 3.0, 0.0], [0.0, 5.0, 0.0], 0.1) - 1.0).abs() < 1e-5);",
            "assert!((lambert_factor([0.0, 1.0, 0.0], [0.0, -1.0, 0.0], 0.15) - 0.15).abs() < 1e-5);",
            "let f = lambert_factor([0.0, 1.0, 0.0], [1.0, 1.0, 0.0], 0.1);\nassert!((f - (0.1 + std::f32::consts::FRAC_1_SQRT_2)).abs() < 1e-5);",
        ],
    ),
    practice!(
        "wgpu_w6e02_challenge_blinn_phong_spec",
        "w6e02",
        "Compute Blinn-Phong half-vector specular term",
        "Implement `fn blinn_phong_spec(normal: [f32; 3], light_dir: [f32; 3], view_dir: [f32; 3], shininess: f32) -> f32`.",
        rules["Normalize normal, light_dir, and view_dir. If dot(n, l) <= 0.0, return 0.0 immediately. Otherwise compute the half-vector h = normalize(l + v) and return dot(n, h).max(0.0).powf(shininess)."],
        example(
            "blinn_phong_spec([0.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 0.0], 32.0)",
            "1.0"
        ),
        "Normalize n, l, and v first, guard with if ndotl <= 0.0 { return 0.0; }, then normalize l + v to get h and raise dot(n, h).max(0.0) to shininess.",
        r##"fn blinn_phong_spec(
    normal: [f32; 3],
    light_dir: [f32; 3],
    view_dir: [f32; 3],
    shininess: f32,
) -> f32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn blinn_phong_spec(
    normal: [f32; 3],
    light_dir: [f32; 3],
    view_dir: [f32; 3],
    shininess: f32,
) -> f32 {
    let norm = |v: [f32; 3]| -> [f32; 3] {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if len > 1e-6 {
            [v[0] / len, v[1] / len, v[2] / len]
        } else {
            [0.0, 0.0, 0.0]
        }
    };
    let n = norm(normal);
    let l = norm(light_dir);
    let v = norm(view_dir);
    if n[0] * l[0] + n[1] * l[1] + n[2] * l[2] <= 0.0 {
        return 0.0;
    }
    let h = norm([l[0] + v[0], l[1] + v[1], l[2] + v[2]]);
    let ndoth = (n[0] * h[0] + n[1] * h[1] + n[2] * h[2]).max(0.0);
    ndoth.powf(shininess)
}"##,
        [
            "assert!((blinn_phong_spec([0.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 0.0], 32.0) - 1.0).abs() < 1e-5);",
            "assert_eq!(blinn_phong_spec([0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 1.0, 0.0], 32.0), 0.0);",
            "let s = blinn_phong_spec([0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], 16.0);\nassert!(s > 0.0 && s < 1.0);",
        ],
    ),
    practice!(
        "wgpu_w6e04_challenge_attenuate_tonemap",
        "w6e04",
        "Apply inverse-square attenuation and Reinhard tone map",
        "Implement `fn attenuate_and_tonemap(hdr_rgb: [f32; 3], distance: f32) -> [f32; 3]`.",
        rules["Compute point-light attenuation = 1.0 / (1.0 + 0.14 * d + 0.07 * d * d) using d = distance.max(0.0), scale each non-negative HDR channel by attenuation (clamping negative inputs to 0.0), and apply Reinhard tone mapping c / (1.0 + c) to each channel."],
        example(
            "attenuate_and_tonemap([1.0, 3.0, 0.0], 0.0)",
            "[0.5, 0.75, 0.0]"
        ),
        "Clamp distance to >= 0.0, compute atten = 1.0 / (1.0 + 0.14 * d + 0.07 * d * d), multiply each clamped HDR channel by atten, then map each value x to x / (1.0 + x).",
        r##"fn attenuate_and_tonemap(hdr_rgb: [f32; 3], distance: f32) -> [f32; 3] {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn attenuate_and_tonemap(hdr_rgb: [f32; 3], distance: f32) -> [f32; 3] {
    let d = distance.max(0.0);
    let atten = 1.0 / (1.0 + 0.14 * d + 0.07 * d * d);
    hdr_rgb.map(|c| {
        let lit = c.max(0.0) * atten;
        lit / (1.0 + lit)
    })
}"##,
        [
            "let out = attenuate_and_tonemap([1.0, 3.0, 0.0], 0.0);\nassert!((out[0] - 0.5).abs() < 1e-5 && (out[1] - 0.75).abs() < 1e-5 && out[2].abs() < 1e-5);",
            "let out = attenuate_and_tonemap([10.0, 10.0, 10.0], 4.0);\nassert!(out[0] > 0.0 && out[0] < 1.0);",
            "let out = attenuate_and_tonemap([-2.0, 2.0, 4.0], 2.0);\nassert_eq!(out[0], 0.0);\nassert!(out[1] < out[2] && out[2] < 1.0);",
        ],
    ),
    practice!(
        "w7e01_challenge_instance_ring",
        "w7e01",
        "Generate orbital ring instance offsets",
        "Implement fn build_ring_offsets(count: usize, radius: f32, y_amp: f32) -> Vec<[f32; 3]>. Return count evenly spaced [x, y, z] positions around a ring using angle = (i as f32 / count as f32) * std::f32::consts::TAU, x = angle.cos() * radius, y = (angle * 2.0).sin() * y_amp, and z = angle.sin() * radius. Return an empty Vec when count == 0.",
        example("build_ring_offsets(0, 2.0, 0.2)", "[]"),
        "Guard count == 0 first, then map 0..count using TAU from std::f32::consts::TAU.",
        r##"fn build_ring_offsets(count: usize, radius: f32, y_amp: f32) -> Vec<[f32; 3]> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn build_ring_offsets(count: usize, radius: f32, y_amp: f32) -> Vec<[f32; 3]> {
    if count == 0 {
        return Vec::new();
    }
    (0..count)
        .map(|i| {
            let angle = (i as f32 / count as f32) * std::f32::consts::TAU;
            [
                angle.cos() * radius,
                (angle * 2.0).sin() * y_amp,
                angle.sin() * radius,
            ]
        })
        .collect()
}
"##,
        [
            "assert!(build_ring_offsets(0, 2.0, 0.2).is_empty());",
            "let pts = build_ring_offsets(4, 2.0, 0.5); assert_eq!(pts.len(), 4); assert!((pts[0][0] - 2.0).abs() < 1e-4 && pts[0][1].abs() < 1e-4 && pts[0][2].abs() < 1e-4);",
            "let pts = build_ring_offsets(4, 2.0, 0.5); assert!(pts[1][0].abs() < 1e-4 && pts[1][1].abs() < 1e-4 && (pts[1][2] - 2.0).abs() < 1e-4);",
            "let pts = build_ring_offsets(8, 3.0, 0.4); assert!((pts[1][1] - 0.4).abs() < 1e-4);",
        ],
    ),
    practice!(
        "w7e03_challenge_dispatch_workgroups",
        "w7e03",
        "Compute ceiling workgroup dispatch count",
        "Implement `fn dispatch_workgroups_1d(item_count: u32, workgroup_size: u32) -> u32`.",
        rules["Return the minimum number of workgroups of size workgroup_size needed to cover item_count items. Return 0 if item_count == 0 or workgroup_size == 0."],
        example("dispatch_workgroups_1d(0, 64)", "0"),
        "Handle item_count == 0 or workgroup_size == 0 early, then use item_count.div_ceil(workgroup_size).",
        r##"fn dispatch_workgroups_1d(item_count: u32, workgroup_size: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn dispatch_workgroups_1d(item_count: u32, workgroup_size: u32) -> u32 {
    if item_count == 0 || workgroup_size == 0 {
        return 0;
    }
    item_count.div_ceil(workgroup_size)
}
"##,
        [
            "assert_eq!(dispatch_workgroups_1d(0, 64), 0);",
            "assert_eq!(dispatch_workgroups_1d(120, 0), 0);",
            "assert_eq!(dispatch_workgroups_1d(120, 64), 2);",
            "assert_eq!(dispatch_workgroups_1d(128, 64), 2);",
            "assert_eq!(dispatch_workgroups_1d(129, 64), 3);",
        ],
    ),
    practice!(
        "w7e04_challenge_vignette_falloff",
        "w7e04",
        "Evaluate smoothstep vignette falloff",
        "Implement `fn vignette_factor(uv: [f32; 2], inner: f32, outer: f32) -> f32`.",
        rules["Compute radial distance d from center [0.5, 0.5], then compute an inverted cubic curve: t = ((outer - d) / (outer - inner)).clamp(0.0, 1.0) and return t * t * (3.0 - 2.0 * t). If (outer - inner).abs() < 1e-6, return 1.0 when d <= inner else 0.0."],
        example("vignette_factor([0.5, 0.5], 0.25, 0.65)", "1.0"),
        "Compute dx = uv[0] - 0.5 and dy = uv[1] - 0.5, take (dx * dx + dy * dy).sqrt(), then clamp and apply the cubic smoothstep polynomial.",
        r##"fn vignette_factor(uv: [f32; 2], inner: f32, outer: f32) -> f32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn vignette_factor(uv: [f32; 2], inner: f32, outer: f32) -> f32 {
    let dx = uv[0] - 0.5;
    let dy = uv[1] - 0.5;
    let d = (dx * dx + dy * dy).sqrt();
    if (outer - inner).abs() < 1e-6 {
        return if d <= inner { 1.0 } else { 0.0 };
    }
    let t = ((outer - d) / (outer - inner)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
"##,
        [
            "assert!((vignette_factor([0.5, 0.5], 0.25, 0.65) - 1.0).abs() < 1e-4);",
            "assert!(vignette_factor([0.0, 0.0], 0.25, 0.65).abs() < 1e-4);",
            "assert!((vignette_factor([0.95, 0.5], 0.25, 0.65) - 0.5).abs() < 1e-4);",
            "assert!((vignette_factor([0.6, 0.5], 0.25, 0.25) - 1.0).abs() < 1e-4);",
        ],
    ),
    practice!(
        "w8e01_challenge_compose_transforms",
        "w8e01",
        "Compose parent-child 4x4 matrices",
        "Implement `fn world_point(parent: [f32; 16], local: [f32; 16], point: [f32; 3]) -> [f32; 3]`.",
        rules["Both matrices are column-major (element at column c, row r is m[c * 4 + r]). Multiply world = parent * local, then multiply world by [point[0], point[1], point[2], 1.0] and return the first three components."],
        example(
            "world_point(identity, identity, [1.0, 2.0, 3.0])",
            "[1.0, 2.0, 3.0]"
        ),
        "Compute the 4x4 matrix product out[c * 4 + r] = sum_k parent[k * 4 + r] * local[c * 4 + k], then multiply each row by the 4D homogeneous point.",
        r##"fn world_point(parent: [f32; 16], local: [f32; 16], point: [f32; 3]) -> [f32; 3] {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn world_point(parent: [f32; 16], local: [f32; 16], point: [f32; 3]) -> [f32; 3] {
    let mut world = [0.0_f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            world[c * 4 + r] = (0..4).map(|k| parent[k * 4 + r] * local[c * 4 + k]).sum();
        }
    }
    let v = [point[0], point[1], point[2], 1.0];
    let mut res = [0.0_f32; 3];
    for r in 0..3 {
        res[r] = (0..4).map(|c| world[c * 4 + r] * v[c]).sum();
    }
    res
}
"##,
        [
            "let id = [1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 0.0,0.0,0.0,1.0]; assert_eq!(world_point(id, id, [1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);",
            "let p = [1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 2.0,0.0,0.0,1.0]; let l = [1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 0.0,3.0,0.0,1.0]; assert_eq!(world_point(p, l, [1.0, 1.0, 1.0]), [3.0, 4.0, 1.0]);",
            "let rot_y_90 = [0.0,0.0,-1.0,0.0, 0.0,1.0,0.0,0.0, 1.0,0.0,0.0,0.0, 0.0,0.0,0.0,1.0]; let l = [1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 2.0,0.0,0.0,1.0]; let out = world_point(rot_y_90, l, [0.0, 0.0, 0.0]); assert!(out[0].abs() < 1e-4 && out[1].abs() < 1e-4 && (out[2] + 2.0).abs() < 1e-4);",
        ],
    ),
    practice!(
        "w8e02_challenge_ray_sphere_hit",
        "w8e02",
        "Intersect picking ray with beacon sphere",
        "Implement fn ray_sphere_hit(origin: [f32; 3], dir: [f32; 3], center: [f32; 3], radius: f32) -> Option<f32>. Assuming dir is a unit vector and origin lies outside the sphere, let oc = origin - center, b = dot(oc, dir), c = dot(oc, oc) - radius * radius, and disc = b * b - c. Return None if disc < 0.0 or the entry hit t = -b - disc.sqrt() is negative; otherwise return Some(t).",
        example(
            "ray_sphere_hit([0.0, 0.0, 5.0], [0.0, 0.0, -1.0], [0.0, 0.0, 0.0], 1.0)",
            "Some(4.0)"
        ),
        "Compute oc component-wise, evaluate the quadratic discriminant b * b - c, and check both disc >= 0.0 and t >= 0.0.",
        r##"fn ray_sphere_hit(
    origin: [f32; 3],
    dir: [f32; 3],
    center: [f32; 3],
    radius: f32,
) -> Option<f32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn ray_sphere_hit(
    origin: [f32; 3],
    dir: [f32; 3],
    center: [f32; 3],
    radius: f32,
) -> Option<f32> {
    let oc = [
        origin[0] - center[0],
        origin[1] - center[1],
        origin[2] - center[2],
    ];
    let b = oc[0] * dir[0] + oc[1] * dir[1] + oc[2] * dir[2];
    let c = oc[0] * oc[0] + oc[1] * oc[1] + oc[2] * oc[2] - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    if t >= 0.0 { Some(t) } else { None }
}
"##,
        [
            "let t = ray_sphere_hit([0.0, 0.0, 5.0], [0.0, 0.0, -1.0], [0.0, 0.0, 0.0], 1.0).unwrap(); assert!((t - 4.0).abs() < 1e-4);",
            "let t = ray_sphere_hit([1.0, 0.0, 5.0], [0.0, 0.0, -1.0], [0.0, 0.0, 0.0], 1.0).unwrap(); assert!((t - 5.0).abs() < 1e-4);",
            "assert_eq!(ray_sphere_hit([2.0, 0.0, 5.0], [0.0, 0.0, -1.0], [0.0, 0.0, 0.0], 1.0), None);",
            "assert_eq!(ray_sphere_hit([0.0, 0.0, -5.0], [0.0, 0.0, -1.0], [0.0, 0.0, 0.0], 1.0), None);",
        ],
    ),
    practice!(
        "w8e03_challenge_smooth_frame_dt",
        "w8e03",
        "Clamp and smooth frame delta time",
        "Implement `fn smooth_frame_dt(prev_dt: f32, raw_dt: f32, max_dt: f32, alpha: f32) -> f32`.",
        rules["Clamp raw_dt into [0.0, max_dt.max(0.0)] and clamp alpha into [0.0, 1.0]. Return prev_dt * (1.0 - a) + clamped_raw * a."],
        example("smooth_frame_dt(0.02, 0.04, 0.05, 0.25)", "0.025"),
        "Use .clamp(0.0, max_dt.max(0.0)) on raw_dt and .clamp(0.0, 1.0) on alpha before blending.",
        r##"fn smooth_frame_dt(prev_dt: f32, raw_dt: f32, max_dt: f32, alpha: f32) -> f32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn smooth_frame_dt(prev_dt: f32, raw_dt: f32, max_dt: f32, alpha: f32) -> f32 {
    let clamped = raw_dt.clamp(0.0, max_dt.max(0.0));
    let a = alpha.clamp(0.0, 1.0);
    prev_dt * (1.0 - a) + clamped * a
}
"##,
        [
            "assert!((smooth_frame_dt(0.02, 0.04, 0.05, 0.25) - 0.025).abs() < 1e-6);",
            "assert!((smooth_frame_dt(0.01, 0.50, 0.05, 0.20) - 0.018).abs() < 1e-6);",
            "assert!((smooth_frame_dt(0.02, -0.10, 0.05, 0.50) - 0.01).abs() < 1e-6);",
            "assert!((smooth_frame_dt(0.02, 0.03, 0.05, 1.50) - 0.03).abs() < 1e-6);",
        ],
    ),
];
