use super::{LivePreviewSnapshot, PreviewCheckStatus};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RgbaColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl RgbaColor {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_u32(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as f32 / 255.0,
            g: ((hex >> 8) & 0xFF) as f32 / 255.0,
            b: (hex & 0xFF) as f32 / 255.0,
            a: 1.0,
        }
    }

    pub fn to_u32_rgb(self) -> u32 {
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u32;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u32;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u32;
        (r << 16) | (g << 8) | b
    }

    pub fn to_u32_rgba(self) -> u32 {
        let a = (self.a.clamp(0.0, 1.0) * 255.0).round() as u32;
        (self.to_u32_rgb() << 8) | a
    }

    pub fn label(self) -> String {
        format!(
            "({:.2}, {:.2}, {:.2}, {:.2})",
            self.r, self.g, self.b, self.a
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WgslStage {
    Vertex,
    Fragment,
    Compute,
}

impl WgslStage {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vertex => "@vertex",
            Self::Fragment => "@fragment",
            Self::Compute => "@compute",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WgslBinding {
    pub group: u32,
    pub binding: u32,
    pub addr_space: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawCallInfo {
    pub vertex_count: Option<u32>,
    pub index_count: Option<u32>,
    pub instance_count: Option<u32>,
    pub draw_calls: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraParams {
    pub fov_deg: Option<f32>,
    pub distance: Option<f32>,
    pub yaw_deg: Option<f32>,
    pub pitch_deg: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightingParams {
    pub ambient: Option<f32>,
    pub shininess: Option<f32>,
    pub rim_strength: Option<f32>,
    pub light_color: Option<RgbaColor>,
}

#[derive(Clone, Debug, Default)]
pub struct WgpuLiveProps {
    pub signature: u64,
    pub has_live_code: bool,
    pub is_incomplete: bool,
    pub has_syntax_issues: bool,
    pub syntax_note: Option<String>,
    pub completion_ratio: f32,
    pub check_status: PreviewCheckStatus,
    pub error_count: usize,
    pub clear_color: Option<RgbaColor>,
    pub shader_colors: Vec<RgbaColor>,
    pub draw: DrawCallInfo,
    pub camera: CameraParams,
    pub lighting: LightingParams,
    pub sample_count: Option<u32>,
    pub workgroup_size: Option<(u32, u32, u32)>,
    pub vignette_enabled: Option<bool>,
    pub stages: Vec<WgslStage>,
    pub bindings: Vec<WgslBinding>,
    pub authored_stages: Vec<WgslStage>,
    pub authored_bindings: Vec<WgslBinding>,
    pub has_depth_stencil: bool,
    pub has_wireframe_hint: bool,
    pub surface_format: Option<String>,
}

impl WgpuLiveProps {
    pub fn from_snapshot(snapshot: &LivePreviewSnapshot) -> Self {
        let mut props = Self {
            check_status: snapshot.check_status,
            error_count: snapshot.error_count,
            completion_ratio: compute_completion_ratio(
                snapshot.typed_chars,
                snapshot.target_chars,
                &snapshot.files,
            ),
            ..Self::default()
        };

        let ordered_live = ordered_sources(&snapshot.files, &snapshot.active_file);
        props.has_live_code = ordered_live.iter().any(|(_, src)| !src.trim().is_empty());

        let mut resolved_consts = BTreeMap::new();
        for (path, src) in &ordered_live {
            if src.trim().is_empty() || !is_rust_file(path) {
                continue;
            }
            collect_rust_numeric_consts(src, &mut resolved_consts);
        }

        for (path, src) in &ordered_live {
            if src.trim().is_empty() {
                continue;
            }
            if is_wgsl_file(path) {
                extract_wgsl_props(src, &mut props);
            } else {
                extract_rust_wgpu_props(src, &resolved_consts, &mut props);
            }

            if let Some(delim_issue) = check_delimiter_balance(src)
                && props.syntax_note.is_none()
            {
                props.has_syntax_issues = true;
                props.syntax_note = Some(format!("{delim_issue} in {path}"));
            }
        }

        if snapshot.error_count > 0 {
            props.has_syntax_issues = true;
            if props.syntax_note.is_none() {
                props.syntax_note = Some(format!(
                    "{} typing {} in buffer",
                    snapshot.error_count,
                    if snapshot.error_count == 1 {
                        "error"
                    } else {
                        "errors"
                    }
                ));
            }
        }

        if !props.has_live_code {
            props.is_incomplete = true;
            let ordered_authored = ordered_sources(&snapshot.authored_files, &snapshot.active_file);
            for (path, src) in &ordered_authored {
                if is_wgsl_file(path) {
                    extract_wgsl_stages_and_bindings(
                        src,
                        &mut props.authored_stages,
                        &mut props.authored_bindings,
                    );
                }
            }
            if props.syntax_note.is_none() {
                props.syntax_note = Some("Buffer empty — showing structural shell".to_string());
            }
        } else {
            props.is_incomplete =
                snapshot.target_chars > 0 && snapshot.typed_chars < snapshot.target_chars;
        }

        props.signature = compute_signature(snapshot, &props);
        props
    }

    pub fn status_summary(&self) -> String {
        if !self.has_live_code {
            return "Empty buffer (structural shell)".to_string();
        }
        if let Some(note) = &self.syntax_note {
            if self.error_count > 0 && !note.contains("error") {
                return format!("{note} ({} errs)", self.error_count);
            }
            return note.clone();
        }
        if self.is_incomplete {
            let pct = (self.completion_ratio * 100.0).round() as usize;
            return format!("Live draft ({pct}% typed)");
        }
        match self.check_status {
            PreviewCheckStatus::Passed => "Verified & synced".to_string(),
            PreviewCheckStatus::Checking => "Checking code...".to_string(),
            PreviewCheckStatus::Failed => "Check failed — previewing live buffer".to_string(),
            PreviewCheckStatus::Idle => "Live buffer synced".to_string(),
        }
    }

    pub fn effective_stages(&self) -> &[WgslStage] {
        if self.stages.is_empty() && !self.has_live_code {
            &self.authored_stages
        } else {
            &self.stages
        }
    }

    pub fn effective_bindings(&self) -> &[WgslBinding] {
        if self.bindings.is_empty() && !self.has_live_code {
            &self.authored_bindings
        } else {
            &self.bindings
        }
    }
}

fn is_wgsl_file(path: &str) -> bool {
    path.ends_with(".wgsl")
}

fn is_rust_file(path: &str) -> bool {
    path.ends_with(".rs") || !path.contains('.')
}

fn compute_completion_ratio(
    typed_chars: usize,
    target_chars: usize,
    files: &BTreeMap<String, String>,
) -> f32 {
    if target_chars > 0 {
        (typed_chars as f32 / target_chars as f32).clamp(0.0, 1.0)
    } else if files.values().any(|s| !s.trim().is_empty()) {
        1.0
    } else {
        0.0
    }
}

fn ordered_sources<'a>(
    files: &'a BTreeMap<String, String>,
    active_file: &str,
) -> Vec<(&'a str, &'a str)> {
    let mut out = Vec::with_capacity(files.len());
    if !active_file.is_empty()
        && let Some((k, v)) = files.get_key_value(active_file)
    {
        out.push((k.as_str(), v.as_str()));
    }
    for (k, v) in files {
        if k != active_file {
            out.push((k.as_str(), v.as_str()));
        }
    }
    out
}

fn compute_signature(snapshot: &LivePreviewSnapshot, props: &WgpuLiveProps) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    snapshot.lesson_id.hash(&mut hasher);
    snapshot.typed_chars.hash(&mut hasher);
    snapshot.error_count.hash(&mut hasher);
    if let Some(c) = props.clear_color {
        c.r.to_bits().hash(&mut hasher);
        c.g.to_bits().hash(&mut hasher);
        c.b.to_bits().hash(&mut hasher);
        c.a.to_bits().hash(&mut hasher);
    }
    props.shader_colors.len().hash(&mut hasher);
    for c in &props.shader_colors {
        c.r.to_bits().hash(&mut hasher);
        c.g.to_bits().hash(&mut hasher);
        c.b.to_bits().hash(&mut hasher);
        c.a.to_bits().hash(&mut hasher);
    }
    props.draw.vertex_count.hash(&mut hasher);
    props.draw.index_count.hash(&mut hasher);
    props.draw.instance_count.hash(&mut hasher);
    props.draw.draw_calls.hash(&mut hasher);
    props.sample_count.hash(&mut hasher);
    props.workgroup_size.hash(&mut hasher);
    props.vignette_enabled.hash(&mut hasher);
    props.stages.hash(&mut hasher);
    props.bindings.hash(&mut hasher);
    props.syntax_note.hash(&mut hasher);
    for (k, v) in &snapshot.files {
        k.hash(&mut hasher);
        v.hash(&mut hasher);
    }
    hasher.finish()
}

fn extract_wgsl_props(src: &str, props: &mut WgpuLiveProps) {
    let clean = strip_comments(src);
    extract_wgsl_stages_and_bindings(&clean, &mut props.stages, &mut props.bindings);
    extract_shader_colors(&clean, &mut props.shader_colors);
    extract_workgroup_size(&clean, &mut props.workgroup_size);
    extract_wgsl_lighting(&clean, &mut props.lighting);

    if clean.contains("vignette") {
        props.vignette_enabled = Some(true);
    }
}

fn extract_rust_wgpu_props(src: &str, consts: &BTreeMap<String, u32>, props: &mut WgpuLiveProps) {
    let clean = strip_comments(src);

    if props.clear_color.is_none() {
        props.clear_color = extract_clear_color(&clean);
    }
    extract_draw_calls(&clean, consts, &mut props.draw);
    extract_camera_params(&clean, &mut props.camera);
    extract_rust_lighting(&clean, &mut props.lighting);

    if props.sample_count.is_none() {
        props.sample_count = extract_named_u32(&clean, "sample_count");
    }
    if clean.contains("DepthStencilState") || clean.contains("Depth32Float") {
        props.has_depth_stencil = true;
    }
    if clean.contains("PolygonMode::Line") {
        props.has_wireframe_hint = true;
    }
    if props.surface_format.is_none() {
        for fmt in [
            "Bgra8UnormSrgb",
            "Rgba8UnormSrgb",
            "Bgra8Unorm",
            "Rgba8Unorm",
        ] {
            if clean.contains(fmt) {
                props.surface_format = Some(fmt.to_string());
                break;
            }
        }
    }
    if props.vignette_enabled.is_none()
        && let Some(val) = extract_named_bool(&clean, "vignette")
    {
        props.vignette_enabled = Some(val);
    }

    // Also inspect embedded WGSL strings if written inline (e.g. `include_str!` won't match,
    // but raw string literals containing `@vertex` or `@fragment` will).
    if clean.contains("@vertex") || clean.contains("@fragment") || clean.contains("@compute") {
        extract_wgsl_stages_and_bindings(&clean, &mut props.stages, &mut props.bindings);
        extract_shader_colors(&clean, &mut props.shader_colors);
        extract_workgroup_size(&clean, &mut props.workgroup_size);
    }
}

fn collect_rust_numeric_consts(src: &str, out: &mut BTreeMap<String, u32>) {
    let clean = strip_comments(src);
    for line in clean.lines() {
        let trimmed = line.trim();
        let rest = trimmed
            .strip_prefix("pub const ")
            .or_else(|| trimmed.strip_prefix("const "))
            .or_else(|| trimmed.strip_prefix("let "));
        if let Some(rest) = rest
            && let Some((lhs, rhs)) = rest.split_once('=')
        {
            let name = lhs
                .split(':')
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches("mut ")
                .trim();
            if is_simple_ident(name)
                && let Some(val) = parse_u32_expr(rhs.trim().trim_end_matches(';'))
            {
                out.insert(name.to_string(), val);
            }
        }
    }

    // Estimate slice length for `const VERTICES: &[Vertex] = &[ ... ];` / `const INDICES: &[u16] = &[ ... ];`
    for marker in ["VERTICES", "INDICES", "CUBE_INDICES", "QUAD_INDICES"] {
        if let Some(pos) = clean.find(marker)
            && let Some(eq_pos) = clean[pos..].find('=')
        {
            let after_eq = &clean[pos + eq_pos + 1..];
            if let Some(open) = after_eq.find('[')
                && let Some(close) = find_matching_delim(after_eq, open, b'[', b']')
            {
                let inner = &after_eq[open + 1..close];
                let count = count_top_level_items(inner);
                if count > 0 {
                    out.insert(format!("{marker}.len"), count as u32);
                }
            }
        }
    }
}

fn is_simple_ident(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn extract_clear_color(src: &str) -> Option<RgbaColor> {
    let mut search_from = 0usize;
    while let Some(rel) = src[search_from..].find("Color") {
        let idx = search_from + rel;
        search_from = idx + 5;

        let prev_ok = idx == 0
            || matches!(
                src.as_bytes()[idx - 1],
                b':' | b' ' | b'\t' | b'\n' | b'(' | b'{' | b'='
            );
        if !prev_ok {
            continue;
        }

        let after = src[idx + 5..].trim_start();
        if let Some(named) = after.strip_prefix("::") {
            if named.starts_with("BLACK") {
                return Some(RgbaColor::new(0.0, 0.0, 0.0, 1.0));
            }
            if named.starts_with("WHITE") {
                return Some(RgbaColor::new(1.0, 1.0, 1.0, 1.0));
            }
            if named.starts_with("RED") {
                return Some(RgbaColor::new(1.0, 0.0, 0.0, 1.0));
            }
            if named.starts_with("GREEN") {
                return Some(RgbaColor::new(0.0, 1.0, 0.0, 1.0));
            }
            if named.starts_with("BLUE") {
                return Some(RgbaColor::new(0.0, 0.0, 1.0, 1.0));
            }
            if named.starts_with("TRANSPARENT") {
                return Some(RgbaColor::new(0.0, 0.0, 0.0, 0.0));
            }
        }

        if let Some(body_start) = after.strip_prefix('{')
            && let Some(end) = body_start.find('}')
        {
            let body = &body_start[..end];
            let r = extract_struct_f32(body, "r");
            let g = extract_struct_f32(body, "g");
            let b = extract_struct_f32(body, "b");
            let a = extract_struct_f32(body, "a").unwrap_or(1.0);
            if let (Some(r), Some(g), Some(b)) = (r, g, b) {
                return Some(RgbaColor::new(
                    r.clamp(0.0, 1.0),
                    g.clamp(0.0, 1.0),
                    b.clamp(0.0, 1.0),
                    a.clamp(0.0, 1.0),
                ));
            }
        }
    }
    None
}

fn extract_struct_f32(body: &str, field: &str) -> Option<f32> {
    for part in body.split(',') {
        let trimmed = part.trim();
        if let Some((k, v)) = trimmed.split_once(':')
            && k.trim() == field
        {
            return parse_f32_expr(v);
        }
    }
    None
}

fn extract_shader_colors(src: &str, out: &mut Vec<RgbaColor>) {
    let mut prioritized = Vec::new();
    let mut regular = Vec::new();

    for line in src.lines() {
        let lower = line.to_ascii_lowercase();
        let is_color_ctx = lower.contains("color")
            || lower.contains("col")
            || lower.contains("albedo")
            || lower.contains("tint")
            || lower.contains("glow")
            || lower.contains("rim")
            || lower.contains("light")
            || lower.contains("return vec4")
            || lower.contains("@location(0)");

        for pat in ["vec4<f32>(", "vec3<f32>(", "vec4f(", "vec3f("] {
            let mut offset = 0usize;
            while let Some(rel) = line[offset..].find(pat) {
                let start = offset + rel + pat.len() - 1;
                offset = start + 1;
                if let Some(close) = find_matching_delim(line, start, b'(', b')') {
                    let inner = &line[start + 1..close];
                    if let Some(col) = parse_vec_color_args(inner) {
                        if is_color_ctx {
                            push_unique_rgba(&mut prioritized, col, 8);
                        } else {
                            push_unique_rgba(&mut regular, col, 8);
                        }
                    }
                }
            }
        }
    }

    for c in prioritized.into_iter().chain(regular) {
        push_unique_rgba(out, c, 8);
    }
}

fn parse_vec_color_args(inner: &str) -> Option<RgbaColor> {
    let parts = split_top_level_args(inner);
    if parts.len() == 2 {
        // Handle `vec4<f32>(vec3<f32>(r, g, b), a)`
        let first = parts[0].trim();
        for prefix in ["vec3<f32>(", "vec3f("] {
            if let Some(rest) = first.strip_prefix(prefix)
                && let Some(stripped) = rest.strip_suffix(')')
                && let Some(mut base) = parse_vec_color_args(stripped)
                && let Some(a) = parse_f32_expr(parts[1].trim())
            {
                base.a = a.clamp(0.0, 1.0);
                return Some(base);
            }
        }
        return None;
    }

    if parts.len() != 3 && parts.len() != 4 {
        return None;
    }
    let r = parse_f32_expr(parts[0].trim())?;
    let g = parse_f32_expr(parts[1].trim())?;
    let b = parse_f32_expr(parts[2].trim())?;
    let a = if parts.len() == 4 {
        parse_f32_expr(parts[3].trim())?
    } else {
        1.0
    };
    if !(0.0..=1.0).contains(&r)
        || !(0.0..=1.0).contains(&g)
        || !(0.0..=1.0).contains(&b)
        || !(0.0..=1.0).contains(&a)
    {
        return None;
    }
    Some(RgbaColor::new(r, g, b, a))
}

fn push_unique_rgba(dest: &mut Vec<RgbaColor>, col: RgbaColor, max_len: usize) {
    if dest.len() >= max_len {
        return;
    }
    let exists = dest.iter().any(|c| {
        (c.r - col.r).abs() < 0.002
            && (c.g - col.g).abs() < 0.002
            && (c.b - col.b).abs() < 0.002
            && (c.a - col.a).abs() < 0.002
    });
    if !exists {
        dest.push(col);
    }
}

fn extract_draw_calls(src: &str, consts: &BTreeMap<String, u32>, draw: &mut DrawCallInfo) {
    let mut pos = 0usize;
    while let Some(rel) = src[pos..].find(".draw_indexed(") {
        let open = pos + rel + ".draw_indexed".len();
        pos = open + 1;
        if let Some(close) = find_matching_delim(src, open, b'(', b')') {
            let args = split_top_level_args(&src[open + 1..close]);
            draw.draw_calls += 1;
            if let Some(arg0) = args.first()
                && let Some(count) = parse_range_count(arg0, consts)
            {
                draw.index_count = Some(draw.index_count.map_or(count, |prev| prev.max(count)));
            }
            if let Some(arg2) = args.get(2)
                && let Some(inst) = parse_range_count(arg2, consts)
            {
                draw.instance_count = Some(draw.instance_count.map_or(inst, |prev| prev.max(inst)));
            }
        }
    }

    pos = 0;
    while let Some(rel) = src[pos..].find(".draw(") {
        let open = pos + rel + ".draw".len();
        pos = open + 1;
        if let Some(close) = find_matching_delim(src, open, b'(', b')') {
            let args = split_top_level_args(&src[open + 1..close]);
            draw.draw_calls += 1;
            if let Some(arg0) = args.first()
                && let Some(count) = parse_range_count(arg0, consts)
            {
                draw.vertex_count = Some(draw.vertex_count.map_or(count, |prev| prev.max(count)));
            }
            if let Some(arg1) = args.get(1)
                && let Some(inst) = parse_range_count(arg1, consts)
            {
                draw.instance_count = Some(draw.instance_count.map_or(inst, |prev| prev.max(inst)));
            }
        }
    }

    // Fallback for generic `0..N` instance loops or ranges if not already captured
    if draw.instance_count.is_none() {
        for key in ["NUM_INSTANCES", "INSTANCE_COUNT", "num_instances"] {
            if let Some(&n) = consts.get(key) {
                draw.instance_count = Some(n);
                break;
            }
        }
    }
}

fn parse_range_count(expr: &str, consts: &BTreeMap<String, u32>) -> Option<u32> {
    let trimmed = expr.trim();
    if let Some((start_s, end_s)) = trimmed.split_once("..") {
        let start = if start_s.trim().is_empty() {
            0
        } else {
            resolve_u32_token(start_s.trim(), consts)?
        };
        let end_clean = end_s.trim().trim_start_matches('=').trim();
        let end = resolve_u32_token(end_clean, consts)?;
        return Some(end.saturating_sub(start));
    }
    None
}

fn resolve_u32_token(token: &str, consts: &BTreeMap<String, u32>) -> Option<u32> {
    let clean = token.trim();
    if let Some(v) = parse_u32_expr(clean) {
        return Some(v);
    }
    if let Some(&v) = consts.get(clean) {
        return Some(v);
    }
    let no_cast = clean
        .split(" as ")
        .next()
        .unwrap_or(clean)
        .trim()
        .trim_end_matches("()");
    if let Some(&v) = consts.get(no_cast) {
        return Some(v);
    }
    if let Some(base) = no_cast.strip_suffix(".len")
        && let Some(&v) = consts.get(&format!("{base}.len"))
    {
        return Some(v);
    }
    if let Some(field) = no_cast.strip_prefix("self.")
        && let Some(&v) = consts.get(field)
    {
        return Some(v);
    }
    None
}

fn extract_camera_params(src: &str, cam: &mut CameraParams) {
    if cam.fov_deg.is_none() {
        cam.fov_deg = extract_angle_deg(src, &["fov_deg", "fovy_deg", "fovy", "fov"]);
    }
    if cam.distance.is_none() {
        cam.distance = extract_named_f32(src, &["distance", "cam_dist", "orbit_radius"]);
    }
    if cam.yaw_deg.is_none() {
        cam.yaw_deg = extract_angle_deg(src, &["yaw_deg", "yaw"]);
    }
    if cam.pitch_deg.is_none() {
        cam.pitch_deg = extract_angle_deg(src, &["pitch_deg", "pitch"]);
    }
}

fn extract_angle_deg(src: &str, names: &[&str]) -> Option<f32> {
    for line in src.lines() {
        let trimmed = line.trim();
        for name in names {
            if let Some(rhs) = extract_rhs_for_field(trimmed, name) {
                if let Some(deg_part) = rhs.split(".to_radians()").next()
                    && rhs.contains(".to_radians()")
                    && let Some(val) = parse_f32_expr(deg_part)
                {
                    return Some(val);
                }
                if let Some(val) = parse_f32_expr(rhs) {
                    if name.ends_with("_deg") || val.abs() > std::f32::consts::TAU {
                        return Some(val);
                    }
                    return Some(val.to_degrees());
                }
            }
        }
    }
    None
}

fn extract_rust_lighting(src: &str, light: &mut LightingParams) {
    if light.ambient.is_none() {
        light.ambient = extract_named_f32(src, &["ambient", "ambient_strength"]);
    }
    if light.shininess.is_none() {
        light.shininess = extract_named_f32(src, &["shininess", "specular_power"]);
    }
    if light.rim_strength.is_none() {
        light.rim_strength = extract_named_f32(src, &["rim_strength", "rim_power"]);
    }
    if light.light_color.is_none() {
        light.light_color = extract_array_rgb(src, "light_color");
    }
}

fn extract_wgsl_lighting(src: &str, light: &mut LightingParams) {
    if light.ambient.is_none() {
        light.ambient = extract_named_f32(src, &["ambient", "ambient_strength"]);
    }
    if light.shininess.is_none() {
        light.shininess = extract_named_f32(src, &["shininess", "spec_power"]);
        if light.shininess.is_none() {
            // Look for `pow(..., 32.0)` in specular context
            for line in src.lines() {
                if (line.contains("spec") || line.contains("half"))
                    && let Some(pos) = line.find("pow(")
                    && let Some(close) = find_matching_delim(line, pos + 3, b'(', b')')
                {
                    let args = split_top_level_args(&line[pos + 4..close]);
                    if let Some(exp) = args.get(1).and_then(|s| parse_f32_expr(s)) {
                        light.shininess = Some(exp);
                        break;
                    }
                }
            }
        }
    }
    if light.rim_strength.is_none() {
        light.rim_strength = extract_named_f32(src, &["rim_strength", "rim_power"]);
    }
    if light.light_color.is_none() {
        for line in src.lines() {
            if line.to_ascii_lowercase().contains("light_color") {
                for pat in ["vec3<f32>(", "vec3f("] {
                    if let Some(pos) = line.find(pat)
                        && let Some(close) =
                            find_matching_delim(line, pos + pat.len() - 1, b'(', b')')
                        && let Some(col) = parse_vec_color_args(&line[pos + pat.len()..close])
                    {
                        light.light_color = Some(col);
                        break;
                    }
                }
            }
        }
    }
}

fn extract_array_rgb(src: &str, name: &str) -> Option<RgbaColor> {
    for line in src.lines() {
        if let Some(rhs) = extract_rhs_for_field(line.trim(), name)
            && let Some(open) = rhs.find('[')
            && let Some(close) = rhs[open..].find(']')
        {
            let parts = split_top_level_args(&rhs[open + 1..open + close]);
            if parts.len() >= 3
                && let (Some(r), Some(g), Some(b)) = (
                    parse_f32_expr(parts[0].trim()),
                    parse_f32_expr(parts[1].trim()),
                    parse_f32_expr(parts[2].trim()),
                )
            {
                return Some(RgbaColor::new(
                    r.clamp(0.0, 1.0),
                    g.clamp(0.0, 1.0),
                    b.clamp(0.0, 1.0),
                    1.0,
                ));
            }
        }
    }
    None
}

fn extract_named_f32(src: &str, names: &[&str]) -> Option<f32> {
    for line in src.lines() {
        let trimmed = line.trim();
        for name in names {
            if let Some(rhs) = extract_rhs_for_field(trimmed, name)
                && let Some(v) = parse_f32_expr(rhs)
            {
                return Some(v);
            }
        }
    }
    None
}

fn extract_named_u32(src: &str, name: &str) -> Option<u32> {
    for line in src.lines() {
        if let Some(rhs) = extract_rhs_for_field(line.trim(), name)
            && let Some(v) = parse_u32_expr(rhs)
        {
            return Some(v);
        }
    }
    None
}

fn extract_named_bool(src: &str, name: &str) -> Option<bool> {
    for line in src.lines() {
        if let Some(rhs) = extract_rhs_for_field(line.trim(), name) {
            let tok = rhs.trim().trim_end_matches([',', ';']);
            if tok == "true" {
                return Some(true);
            }
            if tok == "false" {
                return Some(false);
            }
        }
    }
    None
}

fn extract_rhs_for_field<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let mut pos = 0usize;
    while let Some(rel) = line[pos..].find(name) {
        let idx = pos + rel;
        pos = idx + name.len();
        let before_ok = idx == 0 || !is_ident_byte(line.as_bytes()[idx - 1]);
        let after = &line[idx + name.len()..];
        let after_ok = after.is_empty() || !is_ident_byte(after.as_bytes()[0]);
        if !before_ok || !after_ok {
            continue;
        }
        let after_ws = after.trim_start();
        if let Some(rest) = after_ws.strip_prefix('=') {
            if !rest.starts_with('=') {
                return Some(rest.trim().trim_end_matches(';').trim_end_matches(','));
            }
        } else if let Some(rest) = after_ws.strip_prefix(':') {
            // Skip `name: f32 = val` type annotations by advancing to `=` if present
            if !rest.starts_with(':') {
                if let Some((_, val_after_eq)) = rest.split_once('=') {
                    return Some(
                        val_after_eq
                            .trim()
                            .trim_end_matches(';')
                            .trim_end_matches(','),
                    );
                }
                return Some(rest.trim().trim_end_matches(';').trim_end_matches(','));
            }
        }
    }
    None
}

fn extract_workgroup_size(src: &str, out: &mut Option<(u32, u32, u32)>) {
    if out.is_some() {
        return;
    }
    if let Some(pos) = src.find("@workgroup_size(") {
        let open = pos + "@workgroup_size".len();
        if let Some(close) = find_matching_delim(src, open, b'(', b')') {
            let parts = split_top_level_args(&src[open + 1..close]);
            let x = parts
                .first()
                .and_then(|s| parse_u32_expr(s))
                .unwrap_or(1)
                .max(1);
            let y = parts
                .get(1)
                .and_then(|s| parse_u32_expr(s))
                .unwrap_or(1)
                .max(1);
            let z = parts
                .get(2)
                .and_then(|s| parse_u32_expr(s))
                .unwrap_or(1)
                .max(1);
            *out = Some((x, y, z));
        }
    }
}

fn extract_wgsl_stages_and_bindings(
    src: &str,
    stages: &mut Vec<WgslStage>,
    bindings: &mut Vec<WgslBinding>,
) {
    for (needle, stage) in [
        ("@vertex", WgslStage::Vertex),
        ("@fragment", WgslStage::Fragment),
        ("@compute", WgslStage::Compute),
    ] {
        if src.contains(needle) && !stages.contains(&stage) {
            stages.push(stage);
        }
    }

    let mut pos = 0usize;
    while let Some(rel) = src[pos..].find("@group(") {
        let g_start = pos + rel + "@group(".len();
        pos = g_start;
        let Some(g_close) = src[g_start..].find(')') else {
            break;
        };
        let Some(group) = parse_u32_expr(&src[g_start..g_start + g_close]) else {
            continue;
        };
        let after_group = src[g_start + g_close + 1..].trim_start();
        let Some(after_binding_kw) = after_group.strip_prefix("@binding(") else {
            continue;
        };
        let Some(b_close) = after_binding_kw.find(')') else {
            continue;
        };
        let Some(binding) = parse_u32_expr(&after_binding_kw[..b_close]) else {
            continue;
        };
        let after_binding = after_binding_kw[b_close + 1..].trim_start();
        let Some(after_var) = after_binding.strip_prefix("var") else {
            continue;
        };
        let (addr_space, after_space) = if let Some(rest) = after_var.trim_start().strip_prefix('<')
            && let Some(gt) = rest.find('>')
        {
            (rest[..gt].trim().to_string(), rest[gt + 1..].trim_start())
        } else {
            ("handle".to_string(), after_var.trim_start())
        };
        let name_end = after_space
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .unwrap_or(after_space.len());
        let name = after_space[..name_end].trim().to_string();
        if !name.is_empty() {
            let entry = WgslBinding {
                group,
                binding,
                addr_space,
                name,
            };
            if !bindings.contains(&entry) && bindings.len() < 12 {
                bindings.push(entry);
            }
        }
    }
}

fn parse_f32_expr(raw: &str) -> Option<f32> {
    let cleaned = raw
        .trim()
        .trim_end_matches([',', ';', ')'])
        .trim()
        .trim_end_matches("f32")
        .trim_end_matches("f64")
        .trim_end_matches('f')
        .replace('_', "");
    if let Some((num_s, den_s)) = cleaned.split_once('/') {
        let num = num_s
            .trim()
            .trim_end_matches("f32")
            .trim_end_matches("f64")
            .parse::<f32>()
            .ok()?;
        let den = den_s
            .trim()
            .trim_end_matches("f32")
            .trim_end_matches("f64")
            .parse::<f32>()
            .ok()?;
        if den.abs() > 1e-6 && num.is_finite() && den.is_finite() {
            return Some(num / den);
        }
    }
    cleaned.parse::<f32>().ok().filter(|v| v.is_finite())
}

fn parse_u32_expr(raw: &str) -> Option<u32> {
    let cleaned = raw
        .trim()
        .trim_end_matches([',', ';', ')'])
        .trim()
        .trim_end_matches("u32")
        .trim_end_matches("usize")
        .trim_end_matches('u')
        .replace('_', "");
    cleaned.parse::<u32>().ok()
}

fn split_top_level_args(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut paren = 0i32;
    let mut angle = 0i32;
    let mut bracket = 0i32;
    let mut start = 0usize;
    for (idx, ch) in s.char_indices() {
        match ch {
            '(' => paren += 1,
            ')' => paren = (paren - 1).max(0),
            '[' => bracket += 1,
            ']' => bracket = (bracket - 1).max(0),
            '<' => angle += 1,
            '>' => angle = (angle - 1).max(0),
            ',' if paren == 0 && angle == 0 && bracket == 0 => {
                out.push(&s[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    if start <= s.len() && !s[start..].trim().is_empty() {
        out.push(&s[start..]);
    }
    out
}

fn count_top_level_items(s: &str) -> usize {
    let mut count = 0usize;
    let mut paren = 0i32;
    let mut brace = 0i32;
    let mut bracket = 0i32;
    let mut saw_token = false;
    for ch in s.chars() {
        match ch {
            '(' => {
                paren += 1;
                saw_token = true;
            }
            ')' => paren = (paren - 1).max(0),
            '{' => {
                brace += 1;
                saw_token = true;
            }
            '}' => brace = (brace - 1).max(0),
            '[' => {
                bracket += 1;
                saw_token = true;
            }
            ']' => bracket = (bracket - 1).max(0),
            ',' if paren == 0 && brace == 0 && bracket == 0 => {
                if saw_token {
                    count += 1;
                    saw_token = false;
                }
            }
            c if !c.is_whitespace() => {
                saw_token = true;
            }
            _ => {}
        }
    }
    if saw_token {
        count += 1;
    }
    count
}

fn find_matching_delim(src: &str, open_idx: usize, open: u8, close: u8) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut depth = 0usize;
    let mut i = open_idx;
    while i < bytes.len() {
        if bytes[i] == open {
            depth += 1;
        } else if bytes[i] == close {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn strip_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let bytes = src.as_bytes();
    let mut i = 0usize;
    let mut in_line_comment = false;
    let mut block_depth = 0usize;

    while i < bytes.len() {
        if in_line_comment {
            if bytes[i] == b'\n' {
                in_line_comment = false;
                out.push('\n');
            }
            i += 1;
            continue;
        }
        if block_depth > 0 {
            if src[i..].starts_with("/*") {
                block_depth += 1;
                i += 2;
            } else if src[i..].starts_with("*/") {
                block_depth -= 1;
                i += 2;
            } else {
                i += src[i..].chars().next().map_or(1, char::len_utf8);
            }
            continue;
        }
        if src[i..].starts_with("//") {
            in_line_comment = true;
            i += 2;
            continue;
        }
        if src[i..].starts_with("/*") {
            block_depth = 1;
            i += 2;
            continue;
        }
        if let Some(ch) = src[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn check_delimiter_balance(src: &str) -> Option<&'static str> {
    let stripped = strip_comments(src);
    let mut braces = 0i32;
    let mut parens = 0i32;
    let mut brackets = 0i32;
    let mut in_str = false;
    let mut escaped = false;

    for ch in stripped.chars() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => braces += 1,
            '}' => {
                braces -= 1;
                if braces < 0 {
                    return Some("Extra closing '}'");
                }
            }
            '(' => parens += 1,
            ')' => {
                parens -= 1;
                if parens < 0 {
                    return Some("Extra closing ')'");
                }
            }
            '[' => brackets += 1,
            ']' => {
                brackets -= 1;
                if brackets < 0 {
                    return Some("Extra closing ']'");
                }
            }
            _ => {}
        }
    }

    if braces > 0 {
        Some("Unclosed '{ }'")
    } else if parens > 0 {
        Some("Unclosed '( )'")
    } else if brackets > 0 {
        Some("Unclosed '[ ]'")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot_with_files(files: &[(&str, &str)]) -> LivePreviewSnapshot {
        let mut map = BTreeMap::new();
        let mut total = 0usize;
        for (k, v) in files {
            total += v.len();
            map.insert((*k).to_string(), (*v).to_string());
        }
        LivePreviewSnapshot {
            lesson_id: "w2e02".to_string(),
            chapter_idx: 1,
            lesson_idx: 1,
            lesson_title: "Triangle Pipeline".to_string(),
            lesson_subtitle: "RenderPipeline & draw".to_string(),
            active_file: files
                .first()
                .map(|(k, _)| (*k).to_string())
                .unwrap_or_default(),
            files: map,
            authored_files: BTreeMap::new(),
            typed_chars: total,
            target_chars: total,
            error_count: 0,
            check_status: PreviewCheckStatus::Idle,
        }
    }

    #[test]
    fn extracts_clear_color_and_surface_format() {
        let rs = r#"
            let config = wgpu::SurfaceConfiguration {
                format: wgpu::TextureFormat::Bgra8UnormSrgb,
                color_space: wgpu::SurfaceColorSpace::Auto,
                width: 800,
                height: 600,
            };
            let clear = wgpu::Color { r: 0.04, g: 0.12, b: 0.22, a: 1.0 };
        "#;
        let props = WgpuLiveProps::from_snapshot(&snapshot_with_files(&[("src/main.rs", rs)]));
        let clear = props.clear_color.expect("clear color");
        assert!((clear.r - 0.04).abs() < 0.001);
        assert!((clear.g - 0.12).abs() < 0.001);
        assert!((clear.b - 0.22).abs() < 0.001);
        assert!((clear.a - 1.0).abs() < 0.001);
        assert_eq!(props.surface_format.as_deref(), Some("Bgra8UnormSrgb"));
    }

    #[test]
    fn extracts_shader_colors_stages_and_bindings_from_wgsl() {
        let wgsl = r#"
            @group(0) @binding(0) var<uniform> u_scene: SceneUniform;
            @group(1) @binding(0) var t_diffuse: texture_2d<f32>;
            @group(1) @binding(1) var s_diffuse: sampler;

            @vertex
            fn vs_main(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {
                return vec4<f32>(pos, 1.0);
            }

            @fragment
            fn fs_main() -> @location(0) vec4<f32> {
                let tint = vec3<f32>(0.13, 0.83, 0.93);
                return vec4<f32>(tint, 1.0);
            }
        "#;
        let rs = r#"
            pass.draw(0..3, 0..1);
        "#;
        let props = WgpuLiveProps::from_snapshot(&snapshot_with_files(&[
            ("src/shader.wgsl", wgsl),
            ("src/main.rs", rs),
        ]));
        assert_eq!(props.stages, vec![WgslStage::Vertex, WgslStage::Fragment]);
        assert_eq!(props.bindings.len(), 3);
        assert_eq!(props.bindings[0].group, 0);
        assert_eq!(props.bindings[0].binding, 0);
        assert_eq!(props.bindings[0].addr_space, "uniform");
        assert_eq!(props.bindings[0].name, "u_scene");
        assert_eq!(props.bindings[1].group, 1);
        assert_eq!(props.bindings[1].name, "t_diffuse");
        assert_eq!(props.draw.vertex_count, Some(3));
        assert_eq!(props.draw.instance_count, Some(1));
        assert_eq!(props.draw.draw_calls, 1);
        assert!(!props.shader_colors.is_empty());
        assert!((props.shader_colors[0].r - 0.13).abs() < 0.01);
        assert!((props.shader_colors[0].g - 0.83).abs() < 0.01);
    }

    #[test]
    fn extracts_indexed_instanced_draws_msaa_workgroup_camera_and_lighting() {
        let rs = r#"
            const NUM_INSTANCES: u32 = 128;
            const INDICES: &[u16] = &[0, 1, 2, 0, 2, 3, 4, 5, 6];
            let fov = 52.0_f32.to_radians();
            let distance = 7.5;
            let yaw_deg = 38.0;
            let pitch_deg = 22.0;
            let ambient = 0.14;
            let shininess = 48.0;
            let rim_strength = 0.72;
            let light_color = [1.0, 0.92, 0.75];
            let msaa = wgpu::MultisampleState {
                count: 4,
                sample_count: 4,
                ..Default::default()
            };
            pass.draw_indexed(0..INDICES.len() as u32, 0, 0..NUM_INSTANCES);
        "#;
        let wgsl = r#"
            @compute @workgroup_size(64, 1, 1)
            fn cs_main() {}
            @fragment
            fn fs_post() -> @location(0) vec4<f32> {
                let vignette = smoothstep(0.9, 0.2, 0.5);
                return vec4<f32>(0.2, 0.8, 0.9, vignette);
            }
        "#;
        let props = WgpuLiveProps::from_snapshot(&snapshot_with_files(&[
            ("src/main.rs", rs),
            ("src/compute.wgsl", wgsl),
        ]));
        assert_eq!(props.draw.index_count, Some(9));
        assert_eq!(props.draw.instance_count, Some(128));
        assert_eq!(props.sample_count, Some(4));
        assert_eq!(props.workgroup_size, Some((64, 1, 1)));
        assert_eq!(props.vignette_enabled, Some(true));
        assert!((props.camera.fov_deg.unwrap() - 52.0).abs() < 0.01);
        assert!((props.camera.distance.unwrap() - 7.5).abs() < 0.01);
        assert!((props.camera.yaw_deg.unwrap() - 38.0).abs() < 0.01);
        assert!((props.camera.pitch_deg.unwrap() - 22.0).abs() < 0.01);
        assert!((props.lighting.ambient.unwrap() - 0.14).abs() < 0.001);
        assert!((props.lighting.shininess.unwrap() - 48.0).abs() < 0.01);
        assert!((props.lighting.rim_strength.unwrap() - 0.72).abs() < 0.001);
        let lc = props.lighting.light_color.expect("light_color");
        assert!((lc.g - 0.92).abs() < 0.01);
        assert!(props.stages.contains(&WgslStage::Compute));
        assert!(props.stages.contains(&WgslStage::Fragment));
    }

    #[test]
    fn empty_buffer_uses_authored_only_for_structural_metadata() {
        let mut snap = LivePreviewSnapshot {
            lesson_id: "w4e04".to_string(),
            chapter_idx: 3,
            active_file: "src/shader.wgsl".to_string(),
            ..LivePreviewSnapshot::default()
        };
        snap.files
            .insert("src/shader.wgsl".to_string(), String::new());
        snap.authored_files.insert(
            "src/shader.wgsl".to_string(),
            "@group(0) @binding(0) var<uniform> u_cam: mat4x4<f32>;\n@vertex fn vs() {}\n@fragment fn fs() {}".to_string(),
        );
        let props = WgpuLiveProps::from_snapshot(&snap);
        assert!(!props.has_live_code);
        assert!(props.stages.is_empty());
        assert_eq!(
            props.effective_stages(),
            &[WgslStage::Vertex, WgslStage::Fragment]
        );
        assert_eq!(props.effective_bindings().len(), 1);
    }

    #[test]
    fn handles_incomplete_wgsl_and_rust_buffers_gracefully() {
        let bad_rs = "fn main() { let c = wgpu::Color { r: 0.2, g: ";
        let mut snap = snapshot_with_files(&[("src/main.rs", bad_rs)]);
        snap.error_count = 1;
        let props = WgpuLiveProps::from_snapshot(&snap);
        assert!(props.has_live_code);
        assert!(props.has_syntax_issues);
        assert!(props.syntax_note.is_some());
        assert!(props.clear_color.is_none());
    }
}
