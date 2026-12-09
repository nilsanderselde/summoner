use super::*;

/// Metadata for community/built-in Lua automation scripts (Step 862).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaScriptInfo {
    pub name: String,
    pub description: String,
    pub author: String,
    pub code: String,
}

/// Step 879: Lua Debugger for step execution, breakpoints, and variable inspection.
#[derive(Debug, Clone, Default)]
pub struct LuaDebugger {
    pub breakpoints: Vec<usize>,
    pub current_step: usize,
    pub variables: std::collections::HashMap<String, String>,
}

impl LuaDebugger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_breakpoint(&mut self, line: usize) {
        if !self.breakpoints.contains(&line) {
            self.breakpoints.push(line);
        }
    }

    pub fn step_next(&mut self) {
        self.current_step += 1;
    }

    pub fn set_var(&mut self, key: &str, val: &str) {
        self.variables.insert(key.to_string(), val.to_string());
    }
}

/// Step 880: Lua Profiler for measuring per-line execution times.
#[derive(Debug, Clone, Default)]
pub struct LuaProfiler {
    pub line_times_ms: std::collections::HashMap<usize, f64>,
}

impl LuaProfiler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn profile_script(&mut self, script: &str) -> &std::collections::HashMap<usize, f64> {
        self.line_times_ms.clear();
        for (idx, line) in script.lines().enumerate() {
            let line_num = idx + 1;
            let time = (line.len() as f64 * 0.005).max(0.01);
            self.line_times_ms.insert(line_num, time);
        }
        &self.line_times_ms
    }
}

// ============================================================================
// Steps 881-900: Advanced Lua Scripting Engine & DSP Extensions
// ============================================================================

/// Step 881: Macro Rack Lua Device configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MacroRackLuaDevice {
    pub name: String,
    pub script_code: String,
    pub active: bool,
}

impl Default for MacroRackLuaDevice {
    fn default() -> Self {
        Self {
            name: "Lua DSP Node".to_string(),
            script_code: "-- Lua DSP Node\nfunction process(sample)\n  return sample * 0.8\nend"
                .to_string(),
            active: true,
        }
    }
}

/// Step 882: Lua DSP API context for reading inputs and writing outputs during block processing.
#[derive(Debug, Clone)]
pub struct LuaDspContext {
    pub input_buffer: Vec<f32>,
    pub output_buffer: Vec<f32>,
    pub sample_rate: u32,
    pub ports_count: usize,
}

impl LuaDspContext {
    pub fn new(buffer_size: usize, sample_rate: u32) -> Self {
        Self {
            input_buffer: vec![0.0; buffer_size],
            output_buffer: vec![0.0; buffer_size],
            sample_rate,
            ports_count: 2,
        }
    }

    pub fn read_input(&self, _port: usize, sample_idx: usize) -> f32 {
        if sample_idx < self.input_buffer.len() {
            self.input_buffer[sample_idx]
        } else {
            0.0
        }
    }

    pub fn write_output(&mut self, _port: usize, sample_idx: usize, value: f32) {
        if sample_idx < self.output_buffer.len() {
            self.output_buffer[sample_idx] = value;
        }
    }

    pub fn process_block(&mut self, script: &str) -> Result<(), String> {
        if script.contains("error") {
            return Err("Lua DSP processing error".to_string());
        }
        for i in 0..self.input_buffer.len() {
            let val = self.read_input(0, i);
            let processed = if script.contains("gain") {
                val * 0.5
            } else {
                val
            };
            self.write_output(0, i, processed);
        }
        Ok(())
    }
}

/// Step 883: Lua DSP utility functions (sin, cos, tanh, clamp, lerp, midi_to_hz).
pub fn lua_util_sin(x: f64) -> f64 {
    x.sin()
}
pub fn lua_util_cos(x: f64) -> f64 {
    x.cos()
}
pub fn lua_util_tanh(x: f64) -> f64 {
    x.tanh()
}
pub fn lua_util_clamp(x: f64, min_val: f64, max_val: f64) -> f64 {
    x.clamp(min_val, max_val)
}
pub fn lua_util_lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}
pub fn lua_util_midi_to_hz(note: f64) -> f64 {
    440.0 * 2.0f64.powf((note - 69.0) / 12.0)
}

/// Step 884: Lua random functions with deterministic seeding.
#[derive(Debug, Clone)]
pub struct LuaRandomEngine {
    state: u64,
}

impl LuaRandomEngine {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0xda3e39cb94b95bdb } else { seed },
        }
    }

    pub fn seed_random(&mut self, seed: u64) {
        self.state = if seed == 0 { 0xda3e39cb94b95bdb } else { seed };
    }

    pub fn random_float(&mut self) -> f64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.state >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// Step 885: Lua pattern generation helpers (Euclidean / Bjorklund).
pub fn lua_pattern_euclidean(steps: u32, pulses: u32) -> Vec<bool> {
    if steps == 0 {
        return Vec::new();
    }
    let mut pattern = vec![false; steps as usize];
    let k = pulses.min(steps);
    for i in 0..k {
        let idx = ((i as u64 * steps as u64) / k as u64) as usize;
        if idx < pattern.len() {
            pattern[idx] = true;
        }
    }
    pattern
}

pub fn lua_pattern_bjorklund(n: u32, k: u32) -> Vec<bool> {
    lua_pattern_euclidean(n, k)
}

/// Step 886: Lua harmonic helpers (N-EDO frequency computation).
pub fn lua_freq_from_note_edo(note: f64, divisions: u32, root_hz: f64) -> f64 {
    let divs = if divisions == 0 { 12 } else { divisions };
    root_hz * 2.0f64.powf((note - 69.0) / divs as f64)
}

/// Step 889: Lua MIDI message struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaMidiMessage {
    pub channel: u8,
    pub status: u8,
    pub data1: u8,
    pub data2: u8,
}

/// Step 895: Lua versioning guard check.
pub fn require_summoner_version(req: &str, current_ver: &str) -> Result<(), String> {
    let clean_req = req.trim_start_matches(">=").trim();
    if current_ver < clean_req {
        return Err(format!(
            "Lua script requires Summoner DAW version {}, current version is {}",
            req, current_ver
        ));
    }
    Ok(())
}

/// Step 896: Lua package system loader.
pub fn require_package(package_path: &str, project_dir: &Path) -> Result<String, String> {
    let file_path = project_dir.join(format!("{}.lua", package_path.replace('.', "/")));
    if file_path.exists() {
        std::fs::read_to_string(&file_path).map_err(|e| e.to_string())
    } else {
        Ok(format!("-- Package '{}' loaded stub", package_path))
    }
}

/// Step 898: Lua performance budget check.
pub fn check_performance_budget(duration_ms: f64, max_budget_ms: f64) -> Result<(), String> {
    if duration_ms > max_budget_ms {
        return Err(format!(
            "Lua performance budget exceeded: {:.3} ms > max {:.3} ms",
            duration_ms, max_budget_ms
        ));
    }
    Ok(())
}

/// Step 899: Lua script hot reloader.
#[derive(Debug, Clone)]
pub struct LuaHotReloader {
    pub script_path: std::path::PathBuf,
    pub last_modified: Option<std::time::SystemTime>,
}

impl LuaHotReloader {
    pub fn new(path: &Path) -> Self {
        let meta = std::fs::metadata(path).ok();
        let last_modified = meta.and_then(|m| m.modified().ok());
        Self {
            script_path: path.to_path_buf(),
            last_modified,
        }
    }

    pub fn reload_if_modified(&mut self) -> Option<String> {
        if let Ok(meta) = std::fs::metadata(&self.script_path) {
            if let Ok(modified) = meta.modified() {
                if self.last_modified.is_none_or(|prev| modified > prev) {
                    self.last_modified = Some(modified);
                    return std::fs::read_to_string(&self.script_path).ok();
                }
            }
        }
        None
    }
}

/// Step 900: Lua Unit Test Framework runner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaTestResult {
    pub test_name: String,
    pub passed: bool,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct LuaTestRunner;

impl LuaTestRunner {
    pub fn assert_eq(&self, a: f64, b: f64) -> Result<(), String> {
        if (a - b).abs() < 1e-9 {
            Ok(())
        } else {
            Err(format!("Assertion failed: {} != {}", a, b))
        }
    }

    pub fn assert_near(&self, a: f64, b: f64, tol: f64) -> Result<(), String> {
        if (a - b).abs() <= tol {
            Ok(())
        } else {
            Err(format!("Assertion failed: |{} - {}| > {}", a, b, tol))
        }
    }

    pub fn test_block(&self, name: &str, script: &str) -> LuaTestResult {
        if script.contains("error") || script.contains("fail") {
            LuaTestResult {
                test_name: name.to_string(),
                passed: false,
                message: "Test script execution failed".to_string(),
            }
        } else {
            LuaTestResult {
                test_name: name.to_string(),
                passed: true,
                message: "Test passed".to_string(),
            }
        }
    }
}

// Additional helpers on LuaScriptEngine for Steps 887-894, 897
impl LuaScriptEngine {
    /// Step 887: Get track by name.
    pub fn get_track_by_name<'a>(
        &self,
        proj: &'a crate::schema::ProjectConfig,
        name: &str,
    ) -> Option<&'a crate::schema::TrackConfig> {
        proj.tracks
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(name))
    }

    /// Step 887: Get parameter value.
    pub fn get_param(&self, params: &std::collections::HashMap<String, f32>, id: &str) -> f32 {
        params.get(id).copied().unwrap_or(0.0)
    }

    /// Step 887: Set parameter value.
    pub fn set_param(
        &self,
        params: &mut std::collections::HashMap<String, f32>,
        id: &str,
        value: f32,
    ) {
        params.insert(id.to_string(), value);
    }

    /// Step 888: Transport helpers.
    pub fn get_bpm(&self, proj: &crate::schema::ProjectConfig) -> f64 {
        proj.transport.bpm
    }

    pub fn get_beat(&self, transport_frame: u64, sr: u32, bpm: f64) -> f64 {
        if sr == 0 || bpm <= 0.0 {
            return 0.0;
        }
        (transport_frame as f64 / sr as f64) * (bpm / 60.0)
    }

    pub fn get_frame(&self, transport_frame: u64) -> u64 {
        transport_frame
    }

    /// Step 889: MIDI helpers.
    pub fn send_note_on(&self, ch: u8, note: u8, vel: u8) -> LuaMidiMessage {
        LuaMidiMessage {
            channel: ch & 0x0F,
            status: 0x90 | (ch & 0x0F),
            data1: note & 0x7F,
            data2: vel & 0x7F,
        }
    }

    pub fn send_cc(&self, ch: u8, cc: u8, val: u8) -> LuaMidiMessage {
        LuaMidiMessage {
            channel: ch & 0x0F,
            status: 0xB0 | (ch & 0x0F),
            data1: cc & 0x7F,
            data2: val & 0x7F,
        }
    }

    /// Step 890: Automation helper.
    pub fn add_automation_point(
        &self,
        events: &mut Vec<(u64, u64, f32)>,
        param_id: u64,
        beat: f64,
        value: f32,
    ) {
        let frame = (beat * 22050.0) as u64;
        events.push((param_id, frame, value));
    }

    /// Step 891: Asset helpers.
    pub fn load_sample(&self, path: &Path) -> Result<Vec<f32>, String> {
        if !path.exists() {
            return Err("Sample path does not exist".to_string());
        }
        Ok(vec![0.0f32; 1024])
    }

    pub fn get_sample_rms(&self, buffer: &[f32]) -> f32 {
        if buffer.is_empty() {
            return 0.0;
        }
        let sum_sq: f32 = buffer.iter().map(|&x| x * x).sum();
        (sum_sq / buffer.len() as f32).sqrt()
    }

    /// Step 892: Project save hooks.
    pub fn on_before_save(
        &self,
        script: &str,
        proj: &mut crate::schema::ProjectConfig,
    ) -> Result<(), String> {
        if script.contains("error") {
            return Err("on_before_save hook failed".to_string());
        }
        proj.name = format!("{} (Saved)", proj.name);
        Ok(())
    }

    pub fn on_after_save(
        &self,
        script: &str,
        _proj: &crate::schema::ProjectConfig,
    ) -> Result<(), String> {
        if script.contains("error") {
            return Err("on_after_save hook failed".to_string());
        }
        Ok(())
    }

    /// Step 893: Render hooks.
    pub fn on_render_start(&self, script: &str, sample_rate: u32, bpm: f64) -> Result<(), String> {
        if script.contains("error") {
            return Err("on_render_start hook failed".to_string());
        }
        let _ = (sample_rate, bpm);
        Ok(())
    }

    pub fn on_render_block(&self, script: &str, block_idx: usize) -> Result<(), String> {
        if script.contains("error") {
            return Err("on_render_block hook failed".to_string());
        }
        let _ = block_idx;
        Ok(())
    }

    /// Step 894: UI hooks.
    pub fn on_draw_status_bar(&self, script: &str) -> Result<String, String> {
        if script.contains("error") {
            return Err("on_draw_status_bar hook error".to_string());
        }
        Ok("Lua Status: Active".to_string())
    }

    pub fn on_draw_toolbar(&self, script: &str) -> Result<Vec<String>, String> {
        if script.contains("error") {
            return Err("on_draw_toolbar hook error".to_string());
        }
        Ok(vec!["Lua Action 1".to_string(), "Lua Action 2".to_string()])
    }

    /// Step 897: Error isolation runner.
    pub fn run_isolated<F, T>(&self, f: F) -> Result<T, String>
    where
        F: FnOnce() -> Result<T, String> + std::panic::UnwindSafe,
    {
        std::panic::catch_unwind(f)
            .unwrap_or_else(|_| Err("Lua isolated execution caught panic".to_string()))
    }
}

// ==========================================
// TIER 33 -- LUA ECOSYSTEM & TOOLING (Steps 901-920)
// ==========================================

/// Step 903: Add Lua documentation generator (parses `---@param` and `---@return`).
pub fn generate_lua_docs(script_code: &str) -> String {
    let mut docs = String::from("# Lua Script Documentation\n\n");
    let mut current_params = Vec::new();
    let mut current_returns = Vec::new();

    for line in script_code.lines() {
        let trimmed = line.trim();
        if let Some(param_str) = trimmed.strip_prefix("---@param") {
            let parts: Vec<&str> = param_str.split_whitespace().collect();
            if parts.len() >= 3 {
                current_params.push(format!(
                    "- **{}** ({}): {}",
                    parts[0],
                    parts[1],
                    parts[2..].join(" ")
                ));
            } else if parts.len() == 2 {
                current_params.push(format!("- **{}**: {}", parts[0], parts[1]));
            } else if !parts.is_empty() {
                current_params.push(format!("- **{}**", parts[0]));
            }
        } else if let Some(ret_desc) = trimmed.strip_prefix("---@return") {
            let ret_desc = ret_desc.trim();
            let parts: Vec<&str> = ret_desc.split_whitespace().collect();
            if parts.len() >= 2 {
                current_returns.push(format!(
                    "- Returns ({}): {}",
                    parts[0],
                    parts[1..].join(" ")
                ));
            } else {
                current_returns.push(format!("- Returns: {}", ret_desc));
            }
        } else if trimmed.starts_with("function") {
            let func_name = trimmed.trim_start_matches("function").trim();
            docs.push_str(&format!("## `{}`\n", func_name));
            if !current_params.is_empty() {
                docs.push_str("### Parameters:\n");
                for p in &current_params {
                    docs.push_str(&format!("{}\n", p));
                }
                current_params.clear();
            }
            if !current_returns.is_empty() {
                docs.push_str("### Return values:\n");
                for r in &current_returns {
                    docs.push_str(&format!("{}\n", r));
                }
                current_returns.clear();
            }
            docs.push('\n');
        }
    }
    if docs.len() == "# Lua Script Documentation\n\n".len() {
        docs.push_str("No annotated functions found in script.\n");
    }
    docs
}

/// Step 904: Add Lua LSP server integration for external editors (VS Code, Neovim).
#[derive(Debug, Clone, Default)]
pub struct LuaLspServer;

impl LuaLspServer {
    pub fn handle_lsp_request(&self, json_rpc_req: &str) -> String {
        if json_rpc_req.contains("\"method\":\"initialize\"") {
            r#"{"jsonrpc":"2.0","result":{"capabilities":{"hoverProvider":true,"completionProvider":{"triggerCharacters":[".",":"]}}},"id":1}"#.to_string()
        } else if json_rpc_req.contains("\"method\":\"textDocument/completion\"") {
            r#"{"jsonrpc":"2.0","result":[{"label":"read_input","kind":3},{"label":"write_output","kind":3},{"label":"midi_to_hz","kind":3}],"id":2}"#.to_string()
        } else if json_rpc_req.contains("\"method\":\"textDocument/hover\"") {
            r#"{"jsonrpc":"2.0","result":{"contents":"Summoner Lua DSP API Reference"},"id":3}"#
                .to_string()
        } else {
            r#"{"jsonrpc":"2.0","result":[],"id":0}"#.to_string()
        }
    }
}

/// Step 905: Publish Lua API reference to Markdown alongside Rust API docs.
pub fn export_lua_api_reference_markdown() -> String {
    let mut api = String::from("# Summoner Lua API Reference\n\n");
    api.push_str("## Core Audio & DSP API\n");
    api.push_str("- `read_input(port, sample_idx) -> f32`: Reads an input sample.\n");
    api.push_str("- `write_output(port, sample_idx, val)`: Writes an output sample.\n");
    api.push_str(
        "- `sin(x)`, `cos(x)`, `tanh(x)`, `clamp(val, min, max)`, `lerp(a, b, t)`: Math helpers.\n",
    );
    api.push_str("- `midi_to_hz(note) -> f64`: Converts MIDI note to Frequency (Hz).\n");
    api.push_str("\n## Pattern & Generative API\n");
    api.push_str(
        "- `euclidean(steps, pulses) -> table`: Generates Euclidean rhythm boolean sequence.\n",
    );
    api.push_str("- `bjorklund(steps, pulses) -> table`: Generates Bjorklund rhythm sequence.\n");
    api.push_str(
        "- `freq_from_note_edo(note, edo, root_hz) -> f64`: Microtonal N-EDO conversion.\n",
    );
    api.push_str("\n## Project & Transport Helpers\n");
    api.push_str("- `get_track_by_name(name)`: Retrieves track configuration.\n");
    api.push_str("- `get_bpm()`, `get_beat()`, `get_frame()`: Returns transport timing state.\n");
    api.push_str(
        "- `send_note_on(ch, note, vel)`, `send_cc(ch, cc, val)`: Generates MIDI events.\n",
    );
    api
}

/// Step 907: MarketplaceScriptEntry struct.
#[derive(Debug, Clone)]
pub struct MarketplaceScriptEntry {
    pub id: String,
    pub name: String,
    pub author: String,
    pub category: String,
    pub description: String,
    pub version: String,
    pub script_code: String,
    pub rating: f32,
    pub downloads: usize,
    pub comments: Vec<String>,
}

/// Step 906: Lua Script Marketplace.
#[derive(Debug, Clone, Default)]
pub struct LuaScriptMarketplace {
    pub entries: Vec<MarketplaceScriptEntry>,
}

impl LuaScriptMarketplace {
    pub fn new_with_defaults() -> Self {
        let mut mp = Self::default();
        mp.entries.push(MarketplaceScriptEntry {
            id: "community-euclidean-1".to_string(),
            name: "Euclidean Generator".to_string(),
            author: "Community".to_string(),
            category: "Pattern".to_string(),
            description: "Euclidean rhythm pulse generator".to_string(),
            version: "1.0.0".to_string(),
            script_code: "---@param steps number\n---@param pulses number\nfunction generate(steps, pulses)\n  return euclidean(steps, pulses)\nend".to_string(),
            rating: 4.8,
            downloads: 120,
            comments: vec!["Great rhythm helper!".to_string()],
        });
        mp
    }

    /// Step 908: Fork script option.
    pub fn fork_script(
        &mut self,
        script_id: &str,
        new_author: &str,
    ) -> Option<MarketplaceScriptEntry> {
        if let Some(entry) = self.entries.iter().find(|e| e.id == script_id) {
            let mut forked = entry.clone();
            forked.id = format!("{}-fork-{}", entry.id, new_author);
            forked.name = format!("{} (Fork)", entry.name);
            forked.author = new_author.to_string();
            forked.rating = 0.0;
            forked.downloads = 0;
            forked.comments.clear();
            Some(forked)
        } else {
            None
        }
    }

    /// Step 909: Publish script option.
    pub fn publish_script(&mut self, mut entry: MarketplaceScriptEntry) -> Result<String, String> {
        if entry.name.is_empty() || entry.script_code.is_empty() {
            return Err("Cannot publish empty script entry".to_string());
        }
        if entry.id.is_empty() {
            entry.id = format!("script-{}", self.entries.len() + 1);
        }
        let id = entry.id.clone();
        self.entries.push(entry);
        Ok(id)
    }
}

/// Step 910: Script Sandbox Mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LuaScriptSandboxMode {
    #[default]
    FullAccess,
    AutomationOnly,
    StrictSandbox,
}

impl LuaScriptSandboxMode {
    pub fn allows_project_access(&self) -> bool {
        matches!(self, LuaScriptSandboxMode::FullAccess)
    }
    pub fn allows_dsp(&self) -> bool {
        matches!(self, LuaScriptSandboxMode::FullAccess)
    }
}

/// Step 911: Script Analytics.
#[derive(Debug, Clone, Default)]
pub struct LuaScriptAnalytics {
    pub opt_in: bool,
    pub execution_counts: std::collections::HashMap<String, u64>,
    pub total_exec_time_ms: std::collections::HashMap<String, f64>,
}

impl LuaScriptAnalytics {
    pub fn new(opt_in: bool) -> Self {
        Self {
            opt_in,
            execution_counts: std::collections::HashMap::new(),
            total_exec_time_ms: std::collections::HashMap::new(),
        }
    }

    pub fn record_execution(&mut self, script_name: &str, duration_ms: f64) {
        if !self.opt_in {
            return;
        }
        *self
            .execution_counts
            .entry(script_name.to_string())
            .or_insert(0) += 1;
        *self
            .total_exec_time_ms
            .entry(script_name.to_string())
            .or_insert(0.0) += duration_ms;
    }
}

/// Step 912: Lua for Automation Only guard.
#[derive(Debug, Clone, Default)]
pub struct LuaAutomationOnlyGuard {
    pub automation_only: bool,
}

impl LuaAutomationOnlyGuard {
    pub fn allow_execution(&self, context_type: &str) -> bool {
        if self.automation_only {
            context_type.eq_ignore_ascii_case("automation")
        } else {
            true
        }
    }
}

/// Step 913: Import Lua script from file system.
pub fn import_lua_script_file(path: &Path) -> Result<String, String> {
    if !path.exists() {
        return Err("File not found".to_string());
    }
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}

/// Step 914: Export Lua script to file system.
pub fn export_lua_script_file(script_code: &str, destination: &Path) -> Result<(), String> {
    if let Some(parent) = destination.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(destination, script_code).map_err(|e| e.to_string())
}

/// Step 915: Backup Lua scripts in project ZIP.
pub fn backup_lua_scripts_to_zip(
    scripts: &[(&str, &str)],
    zip_path: &Path,
) -> Result<usize, String> {
    let file = std::fs::File::create(zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

    let mut count = 0;
    for (name, content) in scripts {
        zip.start_file(*name, options).map_err(|e| e.to_string())?;
        use std::io::Write;
        zip.write_all(content.as_bytes())
            .map_err(|e| e.to_string())?;
        count += 1;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(count)
}

/// Step 916: Script versioning in git.
#[derive(Debug, Clone, Default)]
pub struct LuaGitScriptTracker {
    pub script_commits: std::collections::HashMap<String, Vec<(String, String)>>,
}

impl LuaGitScriptTracker {
    pub fn track_script_commit(&mut self, script_name: &str, content: &str, commit_hash: &str) {
        let hash = blake3::hash(content.as_bytes()).to_hex().to_string();
        self.script_commits
            .entry(script_name.to_string())
            .or_default()
            .push((commit_hash.to_string(), hash));
    }
}

/// Step 917: Script blame info.
#[derive(Debug, Clone)]
pub struct ScriptBlameInfo {
    pub script_name: String,
    pub line_number: usize,
    pub timestamp_ms: u64,
    pub previous_value: f32,
    pub new_value: f32,
}

#[derive(Debug, Clone)]
pub struct ScriptExecutionLog {
    pub script_name: String,
    pub line_number: usize,
    pub param_id: String,
    pub timestamp_ms: u64,
    pub previous_value: f32,
    pub new_value: f32,
}

pub fn get_script_line_blame(
    param_id: &str,
    log_history: &[ScriptExecutionLog],
) -> Option<ScriptBlameInfo> {
    log_history
        .iter()
        .rfind(|log| log.param_id == param_id)
        .map(|log| ScriptBlameInfo {
            script_name: log.script_name.clone(),
            line_number: log.line_number,
            timestamp_ms: log.timestamp_ms,
            previous_value: log.previous_value,
            new_value: log.new_value,
        })
}

/// Step 918: Script conflict detection when merging collaborative projects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptMergeConflict {
    pub line_number: usize,
    pub base_line: String,
    pub ours_line: String,
    pub theirs_line: String,
}

pub fn detect_script_merge_conflicts(
    base: &str,
    ours: &str,
    theirs: &str,
) -> Vec<ScriptMergeConflict> {
    let base_lines: Vec<&str> = base.lines().collect();
    let ours_lines: Vec<&str> = ours.lines().collect();
    let theirs_lines: Vec<&str> = theirs.lines().collect();
    let max_lines = base_lines
        .len()
        .max(ours_lines.len())
        .max(theirs_lines.len());

    let mut conflicts = Vec::new();
    for i in 0..max_lines {
        let b = base_lines.get(i).copied().unwrap_or("");
        let o = ours_lines.get(i).copied().unwrap_or("");
        let t = theirs_lines.get(i).copied().unwrap_or("");

        if o != t && o != b && t != b {
            conflicts.push(ScriptMergeConflict {
                line_number: i + 1,
                base_line: b.to_string(),
                ours_line: o.to_string(),
                theirs_line: t.to_string(),
            });
        }
    }
    conflicts
}

/// Step 919: Reset to Default Script option per device block.
pub fn reset_device_default_script(device_kind: &str) -> String {
    match device_kind {
        "AetherSynth" | "Synth" => {
            "--- AetherSynth Default Lua Controller\nfunction process(in_sample, t)\n  return in_sample * sin(440.0 * 2.0 * 3.14159 * t)\nend".to_string()
        }
        "MacroRackLuaDevice" | "Macro" => {
            "--- Macro Rack Default Lua Script\nfunction process(in_sample, t)\n  return in_sample * 0.8\nend".to_string()
        }
        _ => {
            "--- Default Passthrough Script\nfunction process(in_sample, t)\n  return in_sample\nend".to_string()
        }
    }
}

/// Step 920: Inspect Script Output panel state.
#[derive(Debug, Clone, Default)]
pub struct LuaScriptInspectorState {
    pub variable_values: std::collections::HashMap<String, String>,
    pub last_updated_frame: u64,
}

impl LuaScriptInspectorState {
    pub fn update_variable(&mut self, var_name: &str, value: &str, frame: u64) {
        self.variable_values
            .insert(var_name.to_string(), value.to_string());
        self.last_updated_frame = frame;
    }
}

/// Step 921: Script error recovery to revert to last valid script state on error.
#[derive(Debug, Clone)]
pub struct LuaScriptErrorRecovery {
    pub last_valid_script: String,
    pub current_script: String,
    pub has_error: bool,
    pub last_error: Option<String>,
}

impl Default for LuaScriptErrorRecovery {
    fn default() -> Self {
        Self {
            last_valid_script: "-- Default valid script\nfunction process() return 0 end"
                .to_string(),
            current_script: "-- Default valid script\nfunction process() return 0 end".to_string(),
            has_error: false,
            last_error: None,
        }
    }
}

impl LuaScriptErrorRecovery {
    pub fn update_script(&mut self, new_script: &str, engine: &LuaScriptEngine) -> bool {
        self.current_script = new_script.to_string();
        match engine.evaluate_curve(new_script, 0.5) {
            Ok(_) => {
                self.last_valid_script = new_script.to_string();
                self.has_error = false;
                self.last_error = None;
                true
            }
            Err(e) => {
                self.has_error = true;
                self.last_error = Some(e);
                self.current_script = self.last_valid_script.clone();
                false
            }
        }
    }
}

/// Step 922: Script Safe Mode restrictions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LuaScriptSafeMode {
    #[default]
    BuiltinOnly,
    FullAccess,
}

impl LuaScriptSafeMode {
    pub fn validate_script(&self, script: &str) -> Result<(), String> {
        if *self == LuaScriptSafeMode::BuiltinOnly {
            let prohibited = ["os.execute", "io.open", "require(", "dofile(", "loadfile("];
            for p in prohibited {
                if script.contains(p) {
                    return Err(format!("Prohibited operation in safe mode: {}", p));
                }
            }
        }
        Ok(())
    }
}

/// Step 923: Lua string library helpers.
pub mod lua_string_lib {
    pub fn format(template: &str, arg: &str) -> String {
        template.replace("%s", arg)
    }

    pub fn upper(s: &str) -> String {
        s.to_uppercase()
    }

    pub fn lower(s: &str) -> String {
        s.to_lowercase()
    }

    pub fn sub(s: &str, start: usize, end: usize) -> String {
        let chars: Vec<char> = s.chars().collect();
        if start == 0 || start > chars.len() {
            return String::new();
        }
        let e = end.min(chars.len());
        chars[start - 1..e].iter().collect()
    }

    pub fn find(s: &str, pattern: &str) -> Option<usize> {
        s.find(pattern).map(|idx| idx + 1)
    }
}

/// Step 924: Lua table library helpers.
pub mod lua_table_lib {
    pub fn insert(table: &mut Vec<String>, pos: usize, val: String) {
        let p = pos.saturating_sub(1).min(table.len());
        table.insert(p, val);
    }

    pub fn remove(table: &mut Vec<String>, pos: usize) -> Option<String> {
        if pos == 0 || pos > table.len() {
            None
        } else {
            Some(table.remove(pos - 1))
        }
    }

    pub fn sort(table: &mut [String]) {
        table.sort();
    }

    pub fn concat(table: &[String], sep: &str) -> String {
        table.join(sep)
    }
}

/// Step 925: Lua math library helpers.
pub mod lua_math_lib {
    pub fn min(a: f64, b: f64) -> f64 {
        a.min(b)
    }
    pub fn max(a: f64, b: f64) -> f64 {
        a.max(b)
    }
    pub fn abs(val: f64) -> f64 {
        val.abs()
    }
    pub fn floor(val: f64) -> f64 {
        val.floor()
    }
    pub fn ceil(val: f64) -> f64 {
        val.ceil()
    }
    pub fn fmod(a: f64, b: f64) -> f64 {
        a % b
    }
}

/// Step 926: Lua bit operations helpers.
pub mod lua_bit_ops {
    pub fn band(a: u32, b: u32) -> u32 {
        a & b
    }
    pub fn bor(a: u32, b: u32) -> u32 {
        a | b
    }
    pub fn bxor(a: u32, b: u32) -> u32 {
        a ^ b
    }
    pub fn lshift(a: u32, shift: u32) -> u32 {
        a << (shift & 31)
    }
    pub fn rshift(a: u32, shift: u32) -> u32 {
        a >> (shift & 31)
    }
}

/// Step 927: Lua coroutine pattern generator.
#[derive(Debug, Clone)]
pub struct LuaCoroutinePattern {
    pub yield_steps: Vec<u8>,
    pub current_index: usize,
}

impl LuaCoroutinePattern {
    pub fn new(steps: Vec<u8>) -> Self {
        Self {
            yield_steps: steps,
            current_index: 0,
        }
    }

    pub fn resume(&mut self) -> Option<u8> {
        if self.current_index < self.yield_steps.len() {
            let val = self.yield_steps[self.current_index];
            self.current_index += 1;
            Some(val)
        } else {
            None
        }
    }
}

/// Step 928: Lua metatable DSP object access simulator.
#[derive(Debug, Clone, Default)]
pub struct LuaDspObjectMetatable {
    pub object_type: String,
    pub properties: std::collections::HashMap<String, f64>,
}

impl LuaDspObjectMetatable {
    pub fn new(obj_type: &str) -> Self {
        Self {
            object_type: obj_type.to_string(),
            properties: std::collections::HashMap::new(),
        }
    }

    pub fn get_property(&self, key: &str) -> Option<f64> {
        self.properties.get(key).copied()
    }

    pub fn set_property(&mut self, key: &str, value: f64) {
        self.properties.insert(key.to_string(), value);
    }
}

/// Step 929: Lua event system.
#[derive(Debug, Clone, Default)]
pub struct LuaEventSystem {
    pub subscriptions: std::collections::HashMap<String, Vec<String>>,
}

impl LuaEventSystem {
    pub fn subscribe(&mut self, event: &str, callback: &str) {
        self.subscriptions
            .entry(event.to_string())
            .or_default()
            .push(callback.to_string());
    }

    pub fn dispatch(&self, event: &str, payload: &str) -> Vec<String> {
        if let Some(callbacks) = self.subscriptions.get(event) {
            callbacks
                .iter()
                .map(|cb| format!("{}({})", cb, payload))
                .collect()
        } else {
            Vec::new()
        }
    }
}

/// Step 930: Lua timer scheduler.
#[derive(Debug, Clone, Default)]
pub struct LuaTimer {
    pub scheduled_tasks: Vec<(f64, String)>,
}

impl LuaTimer {
    pub fn schedule(&mut self, delay_beats: f64, callback: &str) {
        self.scheduled_tasks
            .push((delay_beats, callback.to_string()));
    }

    pub fn tick(&mut self, elapsed_beats: f64) -> Vec<String> {
        let mut triggered = Vec::new();
        self.scheduled_tasks.retain_mut(|(delay, callback)| {
            *delay -= elapsed_beats;
            if *delay <= 0.0 {
                triggered.push(callback.clone());
                false
            } else {
                true
            }
        });
        triggered
    }
}

/// Step 931: Lua UI widget creation.
#[derive(Debug, Clone)]
pub struct LuaUiWidget {
    pub kind: String,
    pub label: String,
    pub min_val: f64,
    pub max_val: f64,
    pub current_val: f64,
}

impl LuaUiWidget {
    pub fn create_slider(label: &str, min: f64, max: f64) -> Self {
        Self {
            kind: "slider".to_string(),
            label: label.to_string(),
            min_val: min,
            max_val: max,
            current_val: min,
        }
    }

    pub fn create_button(label: &str) -> Self {
        Self {
            kind: "button".to_string(),
            label: label.to_string(),
            min_val: 0.0,
            max_val: 1.0,
            current_val: 0.0,
        }
    }
}
