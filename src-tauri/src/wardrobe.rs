use crate::cats::{self, CatSkinConfig};
use crate::config;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const BUILTIN_CAT_IDS: &[&str] = &[
    "black",
    "ragdoll",
    "orange-tabby",
    "calico",
    "tuxedo",
    "siamese",
    "dafeiyu",
    "naiwa",
];

fn default_plaza_base_url() -> String {
    "https://kurocat.org/skins".to_string()
}

fn default_dims() -> Vec<String> {
    vec!["3d".to_string(), "2d".to_string()]
}

fn default_preferred_mode() -> String {
    "3d".to_string()
}

pub fn empty_accessories() -> serde_json::Value {
    serde_json::json!({
        "headTop": null,
        "face": null,
        "neck": null,
        "headset": false
    })
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WardrobeImportedSkin {
    pub id: String,
    pub short_code: String,
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_dims")]
    pub dimensions: Vec<String>,
    #[serde(default = "default_preferred_mode")]
    pub preferred_mode: String,
    pub skin: CatSkinConfig,
    #[serde(default = "empty_accessories")]
    pub accessories: serde_json::Value,
    #[serde(default, rename = "hasCustomParts2D", alias = "hasCustomParts2d")]
    pub has_custom_parts_2d: bool,
    #[serde(default, rename = "hasCustomParts3D", alias = "hasCustomParts3d")]
    pub has_custom_parts_3d: bool,
    #[serde(default)]
    pub imported_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WardrobeImportedAccessory {
    pub id: String,
    #[serde(default)]
    pub source_skin_id: Option<String>,
    /// "2d" | "3d"
    #[serde(default)]
    pub dimension: Option<String>,
    /// "headTop" | "face" | "neck" | "headset"
    pub slot: String,
    /// Built-in plaza accessory ID (e.g. "witch-hat") or "custom"
    pub accessory_id: String,
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub accent: Option<String>,
    #[serde(default)]
    pub transform: Option<serde_json::Value>,
    #[serde(default)]
    pub has_custom_image: bool,
    #[serde(default)]
    pub image_hash: Option<String>,
    #[serde(default)]
    pub imported_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WardrobeState {
    #[serde(default = "default_plaza_base_url")]
    pub plaza_base_url: String,
    #[serde(default = "empty_accessories")]
    pub active_accessories: serde_json::Value,
    #[serde(default)]
    pub active_asset_skin_id: Option<String>,
    #[serde(default)]
    pub imported_skins: Vec<WardrobeImportedSkin>,
    #[serde(default)]
    pub imported_accessories: Vec<WardrobeImportedAccessory>,
}

impl Default for WardrobeState {
    fn default() -> Self {
        Self {
            plaza_base_url: default_plaza_base_url(),
            active_accessories: empty_accessories(),
            active_asset_skin_id: None,
            imported_skins: Vec::new(),
            imported_accessories: Vec::new(),
        }
    }
}

pub fn wardrobe_path() -> PathBuf {
    config::app_data_dir().join("wardrobe.json")
}

pub fn wardrobe_skins_dir() -> PathBuf {
    config::app_data_dir().join("wardrobe-skins")
}

pub fn wardrobe_thumbs_dir() -> PathBuf {
    config::app_data_dir().join("wardrobe-thumbs")
}

pub fn skin_assets_path(id: &str) -> PathBuf {
    let clean = cats::sanitize_cat_id(id);
    wardrobe_skins_dir().join(format!("{clean}.json"))
}

pub fn sanitize_thumb_key(key: &str) -> String {
    let mut out = String::with_capacity(key.len().min(96));
    for ch in key.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch.to_ascii_lowercase());
            if out.len() >= 96 {
                break;
            }
        }
    }
    out
}

pub fn thumb_file_path(key: &str) -> Option<PathBuf> {
    let clean = sanitize_thumb_key(key);
    if clean.is_empty() {
        return None;
    }
    Some(wardrobe_thumbs_dir().join(format!("{clean}.thumb")))
}

const MAX_THUMB_DATA_URL_BYTES: usize = 256 * 1024;

pub fn save_thumb_data_url(key: &str, data_url: &str) -> Result<(), String> {
    let trimmed = data_url.trim();
    if !(trimmed.starts_with("data:image/webp;base64,")
        || trimmed.starts_with("data:image/png;base64,"))
    {
        return Err("缩略图仅支持 data:image/webp 或 data:image/png".to_string());
    }
    if trimmed.len() > MAX_THUMB_DATA_URL_BYTES {
        return Err("缩略图体积过大，超过 256 KB 限制".to_string());
    }
    let Some(path) = thumb_file_path(key) else {
        return Err("无效的缩略图 key".to_string());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create wardrobe-thumbs dir: {e}"))?;
    }
    let tmp = path.with_extension("thumb.tmp");
    fs::write(&tmp, trimmed.as_bytes()).map_err(|e| format!("Failed to write thumb tmp: {e}"))?;
    if fs::rename(&tmp, &path).is_err() {
        fs::write(&path, trimmed.as_bytes()).map_err(|e| format!("Failed to write thumb: {e}"))?;
        let _ = fs::remove_file(&tmp);
    }
    Ok(())
}

pub fn load_thumb_data_url(key: &str) -> Option<String> {
    let path = thumb_file_path(key)?;
    let raw = fs::read_to_string(&path).ok()?;
    let trimmed = raw.trim();
    if trimmed.starts_with("data:image/webp;base64,") || trimmed.starts_with("data:image/png;base64,")
    {
        Some(trimmed.to_string())
    } else {
        None
    }
}

pub fn delete_thumb(key: &str) {
    if let Some(path) = thumb_file_path(key) {
        let _ = fs::remove_file(path);
    }
}

pub fn delete_thumbs_with_prefix(prefix: &str) {
    let clean_prefix = sanitize_thumb_key(prefix);
    if clean_prefix.is_empty() {
        return;
    }
    let dir = wardrobe_thumbs_dir();
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str() {
            if name.starts_with(&clean_prefix) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

pub fn is_builtin_cat_id(id: &str) -> bool {
    let clean = cats::sanitize_cat_id(id);
    BUILTIN_CAT_IDS.iter().any(|&b| b == clean)
}

pub fn load_wardrobe_state() -> WardrobeState {
    let path = wardrobe_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return WardrobeState::default();
    };
    let mut parsed: WardrobeState = serde_json::from_str(&raw).unwrap_or_default();
    let trimmed_plaza = parsed.plaza_base_url.trim().trim_end_matches('/');
    if trimmed_plaza.is_empty() || trimmed_plaza == "http://127.0.0.1:5179" {
        parsed.plaza_base_url = default_plaza_base_url();
    }
    if !parsed.active_accessories.is_object() {
        parsed.active_accessories = empty_accessories();
    }
    // Backfill legacy imported_accessories without explicit dimension from their source skin
    let skin_dims: std::collections::HashMap<String, String> = parsed
        .imported_skins
        .iter()
        .map(|s| (s.id.clone(), s.preferred_mode.clone()))
        .collect();
    for acc in &mut parsed.imported_accessories {
        if acc.dimension.is_none() {
            let inferred = acc
                .source_skin_id
                .as_deref()
                .and_then(|sid| skin_dims.get(sid))
                .cloned()
                .or_else(|| {
                    acc.source_skin_id.as_deref().and_then(|sid| {
                        if sid.ends_with("-2d") {
                            Some("2d".to_string())
                        } else if sid.ends_with("-3d") {
                            Some("3d".to_string())
                        } else {
                            None
                        }
                    })
                })
                .unwrap_or_else(|| "3d".to_string());
            acc.dimension = Some(inferred);
        }
    }
    dedup_imported_accessories(&mut parsed.imported_accessories);
    parsed
}

fn fnv1a_64_hex(s: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn acc_dim_str(acc: &WardrobeImportedAccessory) -> &str {
    match acc.dimension.as_deref() {
        Some("2d") => "2d",
        _ => "3d",
    }
}

fn dedup_imported_accessories(list: &mut Vec<WardrobeImportedAccessory>) {
    let mut seen_keys = std::collections::HashSet::<String>::new();
    list.retain(|item| {
        let dim = acc_dim_str(item);
        let key = if item.has_custom_image {
            if let Some(h) = item.image_hash.as_deref().filter(|s| !s.is_empty()) {
                format!("custom:{dim}:{}:{h}", item.slot)
            } else {
                format!("custom-name:{dim}:{}:{}", item.slot, item.name)
            }
        } else {
            format!("builtin:{dim}:{}:{}", item.slot, item.accessory_id)
        };
        seen_keys.insert(key)
    });
}

pub fn save_wardrobe_state(state: &WardrobeState) -> Result<(), String> {
    let path = wardrobe_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create wardrobe dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| format!("Failed to serialize wardrobe: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, &json).map_err(|e| format!("Failed to write wardrobe tmp: {e}"))?;
    if fs::rename(&tmp, &path).is_err() {
        fs::write(&path, &json).map_err(|e| format!("Failed to write wardrobe: {e}"))?;
        let _ = fs::remove_file(&tmp);
    }
    Ok(())
}

pub fn save_skin_assets(id: &str, assets: &serde_json::Value) -> Result<(), String> {
    let dir = wardrobe_skins_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create wardrobe-skins dir: {e}"))?;
    let path = skin_assets_path(id);
    let json = serde_json::to_string(assets)
        .map_err(|e| format!("Failed to serialize skin assets: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, &json).map_err(|e| format!("Failed to write skin assets tmp: {e}"))?;
    if fs::rename(&tmp, &path).is_err() {
        fs::write(&path, &json).map_err(|e| format!("Failed to write skin assets: {e}"))?;
        let _ = fs::remove_file(&tmp);
    }
    Ok(())
}

pub fn load_skin_assets(id: &str) -> serde_json::Value {
    let path = skin_assets_path(id);
    let Ok(raw) = fs::read_to_string(&path) else {
        return serde_json::json!({});
    };
    serde_json::from_str(&raw).unwrap_or_else(|_| serde_json::json!({}))
}

pub fn delete_skin_assets(id: &str) {
    let _ = fs::remove_file(skin_assets_path(id));
}

fn known_accessory_label(id: &str) -> String {
    match id {
        "witch-hat" => "星夜小巫师帽",
        "beret" => "法式奶油贝雷帽",
        "sprout" => "幸运小发芽",
        "halo" => "浮空天使光环",
        "straw-hat" => "夏日海风草帽",
        "fish-clip" => "招财小鱼发卡",
        "chef-hat" => "小主厨高帽",
        "bucket-hat" => "软萌奶酪渔夫帽",
        "pixel-shades" => "大佬像素黑超墨镜",
        "round-glasses" => "学霸金丝圆框眼镜",
        "heart-blush" => "星光爱心腮红贴",
        "red-bowtie" => "绅士丝绒蝴蝶领结",
        "headset" => "KuroCat 霓虹电竞耳机",
        other => other,
    }
    .to_string()
}

/// Strips heavy data URLs out of an accessories JSON object for compact storage in `wardrobe.json`
/// while preserving slot IDs, colors, and X/Y/scale transforms.
pub fn strip_heavy_accessory_fields(raw: &serde_json::Value) -> serde_json::Value {
    let Some(obj) = raw.as_object() else {
        return empty_accessories();
    };
    let mut clean = serde_json::Map::new();
    for k in [
        "headTop",
        "headTopColor",
        "headTopAccent",
        "face",
        "neck",
        "neckColor",
        "neckAccent",
        "headset",
        "transforms",
    ] {
        if let Some(v) = obj.get(k) {
            clean.insert(k.to_string(), v.clone());
        }
    }
    if let Some(slots) = obj.get("customSlotAccessories").and_then(|v| v.as_object()) {
        let mut meta = serde_json::Map::new();
        for (slot, val) in slots {
            if let Some(s_obj) = val.as_object() {
                if s_obj
                    .get("dataUrl")
                    .and_then(|d| d.as_str())
                    .map(|s| !s.is_empty())
                    .unwrap_or(false)
                {
                    meta.insert(
                        slot.clone(),
                        serde_json::json!({
                            "id": s_obj.get("id").and_then(|v| v.as_str()).unwrap_or("custom"),
                            "slot": slot,
                            "name": s_obj.get("name").and_then(|v| v.as_str()).unwrap_or("自定义饰品"),
                        }),
                    );
                }
            }
        }
        if !meta.is_empty() {
            clean.insert("customSlotMeta".to_string(), serde_json::Value::Object(meta));
        }
    }
    serde_json::Value::Object(clean)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSkinResult {
    pub skin: WardrobeImportedSkin,
    pub wardrobe: WardrobeState,
}

/// Imports a full plaza skin package (skin + accessories + optional customParts2D & custom slot PNGs),
/// saves into `cats.json`, `wardrobe.json`, and `wardrobe-skins/<id>.json`, and extracts worn plaza
/// accessories into `wardrobe.imported_accessories`.
pub fn import_skin_package(
    state: &mut WardrobeState,
    payload: serde_json::Value,
) -> Result<ImportSkinResult, String> {
    let Some(obj) = payload.as_object() else {
        return Err("导出码内容必须是合法 JSON 对象".to_string());
    };

    let raw_skin = obj
        .get("skin")
        .ok_or_else(|| "缺少 skin 字段，无法导入".to_string())?;
    let mut cat: CatSkinConfig =
        serde_json::from_value(raw_skin.clone()).map_err(|e| format!("皮肤参数格式无效：{e}"))?;

    let raw_acc = obj
        .get("accessories")
        .cloned()
        .unwrap_or_else(empty_accessories);
    let compact_acc = strip_heavy_accessory_fields(&raw_acc);

    let has_part_entries = |v: &serde_json::Value| -> bool {
        v.as_object()
            .map(|m| {
                m.values().any(|p| {
                    p.get("croppedDataUrl")
                        .and_then(|d| d.as_str())
                        .map(|s| !s.is_empty())
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    };
    let custom_parts_2d = obj.get("customParts2D").filter(|v| has_part_entries(v));
    let custom_parts_3d = obj.get("customParts3D").filter(|v| has_part_entries(v));
    let has_custom_parts_2d = custom_parts_2d.is_some();
    let has_custom_parts_3d = custom_parts_3d.is_some();

    let raw_short_code = obj
        .get("shortCode")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| !s.is_empty());

    let code_mode: Option<&str> = raw_short_code.as_deref().and_then(|sc| {
        if sc.starts_with("KC2D-") {
            Some("2d")
        } else if sc.starts_with("KC3D-") {
            Some("3d")
        } else {
            None
        }
    });

    let parsed_dimensions: Vec<String> = obj
        .get("dimensions")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .filter(|&s| s == "2d" || s == "3d")
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let preferred_mode = if has_custom_parts_3d && !has_custom_parts_2d {
        "3d".to_string()
    } else if has_custom_parts_2d && !has_custom_parts_3d {
        "2d".to_string()
    } else if let Some(pm) = obj
        .get("preferredMode")
        .and_then(|v| v.as_str())
        .filter(|&s| s == "2d" || s == "3d")
    {
        pm.to_string()
    } else if let Some(cm) = code_mode {
        cm.to_string()
    } else if parsed_dimensions.iter().any(|d| d == "3d") {
        "3d".to_string()
    } else if !parsed_dimensions.is_empty() {
        parsed_dimensions[0].clone()
    } else {
        "3d".to_string()
    };

    let dimensions: Vec<String> = if !parsed_dimensions.is_empty() {
        parsed_dimensions
    } else {
        vec![preferred_mode.clone()]
    };

    let short_code = raw_short_code.unwrap_or_else(|| {
        let prefix = if preferred_mode == "2d" { "KC2D" } else { "KC3D" };
        format!("{prefix}-{}", now_unix_secs() % 1_000_000)
    });

    let raw_id = obj
        .get("id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&cat.id);
    let base_id_sanitized = cats::sanitize_cat_id(raw_id);
    let base_stripped = base_id_sanitized
        .strip_suffix("-2d")
        .or_else(|| base_id_sanitized.strip_suffix("-3d"))
        .unwrap_or(&base_id_sanitized);
    let clean_id = if is_builtin_cat_id(base_stripped) || base_stripped.is_empty() {
        let code_slug = cats::sanitize_cat_id(&short_code);
        let slug_base = code_slug
            .strip_suffix("-2d")
            .or_else(|| code_slug.strip_suffix("-3d"))
            .unwrap_or(&code_slug);
        cats::sanitize_cat_id(&format!("plaza-{slug_base}-{preferred_mode}"))
    } else {
        cats::sanitize_cat_id(&format!("{base_stripped}-{preferred_mode}"))
    };

    let title = obj
        .get("title")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if cat.name.trim().is_empty() {
                "导入小猫"
            } else {
                cat.name.trim()
            }
        })
        .chars()
        .take(32)
        .collect::<String>();

    cat.id = clean_id.clone();
    cat.name = title.clone();
    cat.builtin = false;
    let saved_cat = cats::upsert_custom_cat(cat)?;

    let custom_slot_accs = raw_acc.get("customSlotAccessories").filter(|v| {
        v.as_object()
            .map(|m| {
                m.values().any(|entry| {
                    entry
                        .get("dataUrl")
                        .and_then(|d| d.as_str())
                        .map(|s| !s.is_empty())
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    });
    let custom_sticker = raw_acc.get("customSticker").filter(|v| {
        v.get("dataUrl")
            .and_then(|d| d.as_str())
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    });

    let has_assets = has_custom_parts_2d || has_custom_parts_3d || custom_slot_accs.is_some() || custom_sticker.is_some();
    if has_assets {
        let assets_doc = serde_json::json!({
            "customParts2D": custom_parts_2d.cloned().unwrap_or_else(|| serde_json::json!({})),
            "customParts3D": custom_parts_3d.cloned().unwrap_or_else(|| serde_json::json!({})),
            "customSlotAccessories": custom_slot_accs.cloned().unwrap_or_else(|| serde_json::json!({})),
            "customSticker": custom_sticker.cloned().unwrap_or(serde_json::Value::Null),
        });
        save_skin_assets(&clean_id, &assets_doc)?;
    } else {
        delete_skin_assets(&clean_id);
    }

    // Clear stale thumbnails for this skin and persist incoming thumbnail if provided
    delete_thumbs_with_prefix(&format!("cat-3d-{clean_id}"));
    delete_thumbs_with_prefix(&format!("cat-2d-{clean_id}"));
    if let Some(thumb) = obj.get("thumbnail").and_then(|v| v.as_str()) {
        let _ = save_thumb_data_url(&format!("cat-{preferred_mode}-{clean_id}"), thumb);
    }

    let now = now_unix_secs();
    let entry = WardrobeImportedSkin {
        id: clean_id.clone(),
        short_code: short_code.clone(),
        name: title,
        author: obj
            .get("author")
            .and_then(|v| v.as_str())
            .unwrap_or("社区创作者")
            .trim()
            .chars()
            .take(24)
            .collect(),
        description: obj
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .chars()
            .take(160)
            .collect(),
        dimensions,
        preferred_mode,
        skin: saved_cat,
        accessories: compact_acc.clone(),
        has_custom_parts_2d,
        has_custom_parts_3d,
        imported_at: now,
    };

    if let Some(pos) = state
        .imported_skins
        .iter()
        .position(|s| s.id == entry.id || s.short_code == entry.short_code)
    {
        state.imported_skins[pos] = entry.clone();
    } else {
        state.imported_skins.insert(0, entry.clone());
    }

    // Extract any worn plaza accessories from this skin into `imported_accessories` (scoped to 2D/3D)
    extract_accessories_into_wardrobe(state, &clean_id, &entry.preferred_mode, &raw_acc, now);

    state.active_accessories = compact_acc;
    state.active_asset_skin_id = if has_assets {
        Some(clean_id.clone())
    } else {
        None
    };

    save_wardrobe_state(state)?;
    Ok(ImportSkinResult {
        skin: entry,
        wardrobe: state.clone(),
    })
}

fn extract_accessories_into_wardrobe(
    state: &mut WardrobeState,
    skin_id: &str,
    dimension: &str,
    raw_acc: &serde_json::Value,
    now: u64,
) {
    let Some(obj) = raw_acc.as_object() else {
        return;
    };
    let dim = if dimension == "2d" { "2d" } else { "3d" };
    let transforms = obj.get("transforms").and_then(|v| v.as_object());

    for (slot, color_key, accent_key) in [
        ("headTop", Some("headTopColor"), Some("headTopAccent")),
        ("face", None, None),
        ("neck", Some("neckColor"), Some("neckAccent")),
    ] {
        if let Some(acc_id) = obj
            .get(slot)
            .and_then(|v| v.as_str())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            // Never add a duplicate if this accessory already exists for the same (dimension, slot, accessory_id)
            let already_exists = state.imported_accessories.iter().any(|existing| {
                !existing.has_custom_image
                    && acc_dim_str(existing) == dim
                    && existing.slot == slot
                    && existing.accessory_id == acc_id
            });
            if already_exists {
                continue;
            }
            let color = color_key
                .and_then(|k| obj.get(k))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let accent = accent_key
                .and_then(|k| obj.get(k))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let transform = transforms.and_then(|t| t.get(slot)).cloned();
            let item_id = format!("acc-{dim}-{slot}-{acc_id}");
            let item = WardrobeImportedAccessory {
                id: item_id,
                source_skin_id: Some(skin_id.to_string()),
                dimension: Some(dim.to_string()),
                slot: slot.to_string(),
                accessory_id: acc_id.to_string(),
                name: known_accessory_label(acc_id),
                color,
                accent,
                transform,
                has_custom_image: false,
                image_hash: None,
                imported_at: now,
            };
            state.imported_accessories.insert(0, item);
        }
    }

    if let Some(custom_slots) = obj.get("customSlotAccessories").and_then(|v| v.as_object()) {
        for (slot, val) in custom_slots {
            if let Some(s_obj) = val.as_object() {
                let Some(data_url) = s_obj
                    .get("dataUrl")
                    .and_then(|d| d.as_str())
                    .filter(|s| !s.is_empty())
                else {
                    continue;
                };
                let name = s_obj
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("自定义饰品")
                    .to_string();
                let img_hash = fnv1a_64_hex(data_url);
                // Never add a duplicate custom uploaded accessory with the same image hash in the same (dim, slot)
                let already_exists = state.imported_accessories.iter().any(|existing| {
                    existing.has_custom_image
                        && acc_dim_str(existing) == dim
                        && existing.slot == *slot
                        && (existing.image_hash.as_deref() == Some(img_hash.as_str())
                            || (existing.image_hash.is_none() && existing.name == name))
                });
                if already_exists {
                    continue;
                }
                let transform = transforms.and_then(|t| t.get(slot)).cloned();
                let item_id = format!("acc-custom-{dim}-{slot}-{}", &img_hash[..8]);
                let item = WardrobeImportedAccessory {
                    id: item_id,
                    source_skin_id: Some(skin_id.to_string()),
                    dimension: Some(dim.to_string()),
                    slot: slot.clone(),
                    accessory_id: "custom".to_string(),
                    name,
                    color: None,
                    accent: None,
                    transform,
                    has_custom_image: true,
                    image_hash: Some(img_hash),
                    imported_at: now,
                };
                state.imported_accessories.insert(0, item);
            }
        }
    }
}

/// Syncs user accessory adjustments (X/Y/scale transforms and colors) made in the client Wardrobe
/// back into the active imported skin (if wearing one) and the corresponding `imported_accessories` entries.
pub fn sync_adjusted_accessories(
    state: &mut WardrobeState,
    active_skin_id: &str,
    active_dim: &str,
    persist_to_skin: bool,
) {
    if persist_to_skin {
        if let Some(skin_entry) = state
            .imported_skins
            .iter_mut()
            .find(|s| s.id == active_skin_id)
        {
            skin_entry.accessories = state.active_accessories.clone();
        }
    }

    let dim = if active_dim == "2d" { "2d" } else { "3d" };
    let Some(obj) = state.active_accessories.as_object() else {
        return;
    };
    let transforms = obj.get("transforms").and_then(|v| v.as_object());

    for (slot, color_key, accent_key) in [
        ("headTop", Some("headTopColor"), Some("headTopAccent")),
        ("face", None, None),
        ("neck", Some("neckColor"), Some("neckAccent")),
    ] {
        if let Some(acc_id) = obj.get(slot).and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            let tf = transforms.and_then(|t| t.get(slot)).cloned();
            let col = color_key
                .and_then(|k| obj.get(k))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let accent = accent_key
                .and_then(|k| obj.get(k))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            if let Some(entry) = state.imported_accessories.iter_mut().find(|a| {
                !a.has_custom_image
                    && acc_dim_str(a) == dim
                    && a.slot == slot
                    && a.accessory_id == acc_id
            }) {
                if tf.is_some() {
                    entry.transform = tf;
                }
                if col.is_some() {
                    entry.color = col;
                }
                if accent.is_some() {
                    entry.accent = accent;
                }
            }
        }
    }

    if let Some(custom_meta) = obj.get("customSlotMeta").and_then(|v| v.as_object()) {
        for (slot, meta_val) in custom_meta {
            let custom_id = meta_val.get("id").and_then(|v| v.as_str());
            let tf = transforms.and_then(|t| t.get(slot)).cloned();
            if let Some(tf_val) = tf {
                if let Some(entry) = state.imported_accessories.iter_mut().find(|a| {
                    a.has_custom_image
                        && acc_dim_str(a) == dim
                        && a.slot == *slot
                        && (custom_id.map(|cid| a.id == cid).unwrap_or(false)
                            || a.source_skin_id.as_deref() == state.active_asset_skin_id.as_deref())
                }) {
                    entry.transform = Some(tf_val);
                }
            }
        }
    }
}

pub fn delete_imported_skin(state: &mut WardrobeState, id: &str) -> Result<bool, String> {
    let clean_id = cats::sanitize_cat_id(id);
    if is_builtin_cat_id(&clean_id) {
        return Err("客户端初始预设不可删除".to_string());
    }
    let before = state.imported_skins.len();
    state.imported_skins.retain(|s| s.id != clean_id);
    // Remove custom-image accessories strictly owned by this skin
    state
        .imported_accessories
        .retain(|a| !(a.has_custom_image && a.source_skin_id.as_deref() == Some(clean_id.as_str())));
    let _ = cats::delete_custom_cat(&clean_id);
    delete_skin_assets(&clean_id);
    delete_thumbs_with_prefix(&format!("cat-3d-{clean_id}"));
    delete_thumbs_with_prefix(&format!("cat-2d-{clean_id}"));
    if state.active_asset_skin_id.as_deref() == Some(clean_id.as_str()) {
        state.active_asset_skin_id = None;
        state.active_accessories = empty_accessories();
    }
    save_wardrobe_state(state)?;
    Ok(state.imported_skins.len() < before)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportAccessoryResult {
    pub accessory: WardrobeImportedAccessory,
    pub wardrobe: WardrobeState,
}

/// Imports a standalone accessory from a `KCA-` / `KCA1-` code into `imported_accessories`
/// (deduplicated per supported dimension) and optionally equips ONLY its slot onto the active cat
/// without replacing the current cat skin or other accessory slots.
pub fn import_single_accessory(
    state: &mut WardrobeState,
    payload: serde_json::Value,
    equip_immediately: bool,
) -> Result<ImportAccessoryResult, String> {
    let res = import_single_accessory_in_memory(state, payload, equip_immediately)?;
    save_wardrobe_state(state)?;
    Ok(res)
}

fn import_single_accessory_in_memory(
    state: &mut WardrobeState,
    payload: serde_json::Value,
    equip_immediately: bool,
) -> Result<ImportAccessoryResult, String> {
    let obj = payload
        .as_object()
        .ok_or_else(|| "饰品包格式无效：必须为 JSON 对象".to_string())?;
    let slot = obj
        .get("slot")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| matches!(*s, "headTop" | "face" | "neck" | "headset"))
        .ok_or_else(|| "饰品槽位无效（仅支持 headTop / face / neck / headset）".to_string())?;
    let accessory_id = obj
        .get("accessoryId")
        .or_else(|| obj.get("id"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && s.len() <= 48)
        .ok_or_else(|| "饰品 ID 无效".to_string())?;

    let display_name = obj
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| known_accessory_label(accessory_id));

    let color = obj
        .get("color")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let accent = obj
        .get("accent")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let transform = obj.get("transform").filter(|v| v.is_object()).cloned();

    let mut dims: Vec<String> = obj
        .get("dimensions")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| s == "3d" || s == "2d")
                .collect()
        })
        .unwrap_or_default();
    if dims.is_empty() {
        dims = vec!["3d".to_string(), "2d".to_string()];
    }
    dims.sort();
    dims.dedup();
    // Keep 3d first when both are present
    dims.sort_by(|a, b| b.cmp(a));

    let now = now_unix_secs();
    let mut primary_entry: Option<WardrobeImportedAccessory> = None;

    for dim in &dims {
        if let Some(existing) = state.imported_accessories.iter_mut().find(|a| {
            !a.has_custom_image
                && acc_dim_str(a) == dim.as_str()
                && a.slot == slot
                && a.accessory_id == accessory_id
        }) {
            existing.name = display_name.clone();
            if color.is_some() {
                existing.color = color.clone();
            }
            if accent.is_some() {
                existing.accent = accent.clone();
            }
            if transform.is_some() {
                existing.transform = transform.clone();
            }
            existing.imported_at = now;
            if primary_entry.is_none() {
                primary_entry = Some(existing.clone());
            }
        } else {
            let item = WardrobeImportedAccessory {
                id: format!("acc-{dim}-{slot}-{accessory_id}"),
                source_skin_id: None,
                dimension: Some(dim.clone()),
                slot: slot.to_string(),
                accessory_id: accessory_id.to_string(),
                name: display_name.clone(),
                color: color.clone(),
                accent: accent.clone(),
                transform: transform.clone(),
                has_custom_image: false,
                image_hash: None,
                imported_at: now,
            };
            if primary_entry.is_none() {
                primary_entry = Some(item.clone());
            }
            state.imported_accessories.insert(0, item);
        }
    }

    if equip_immediately {
        if !state.active_accessories.is_object() {
            state.active_accessories = empty_accessories();
        }
        if let Some(active) = state.active_accessories.as_object_mut() {
            if slot == "headset" {
                active.insert("headset".to_string(), serde_json::Value::Bool(true));
            } else {
                active.insert(
                    slot.to_string(),
                    serde_json::Value::String(accessory_id.to_string()),
                );
                if slot == "headTop" {
                    if let Some(c) = &color {
                        active.insert("headTopColor".to_string(), serde_json::Value::String(c.clone()));
                    } else {
                        active.remove("headTopColor");
                    }
                    if let Some(a) = &accent {
                        active.insert("headTopAccent".to_string(), serde_json::Value::String(a.clone()));
                    } else {
                        active.remove("headTopAccent");
                    }
                } else if slot == "neck" {
                    if let Some(c) = &color {
                        active.insert("neckColor".to_string(), serde_json::Value::String(c.clone()));
                    } else {
                        active.remove("neckColor");
                    }
                    if let Some(a) = &accent {
                        active.insert("neckAccent".to_string(), serde_json::Value::String(a.clone()));
                    } else {
                        active.remove("neckAccent");
                    }
                }
            }
            if let Some(meta) = active.get_mut("customSlotMeta").and_then(|v| v.as_object_mut()) {
                meta.remove(slot);
            }
            if let Some(tf) = &transform {
                let tmap = active
                    .entry("transforms".to_string())
                    .or_insert_with(|| serde_json::json!({}));
                if let Some(tobj) = tmap.as_object_mut() {
                    tobj.insert(slot.to_string(), tf.clone());
                }
            }
        }
    }

    Ok(ImportAccessoryResult {
        accessory: primary_entry.unwrap(),
        wardrobe: state.clone(),
    })
}

pub fn delete_imported_accessory(state: &mut WardrobeState, acc_entry_id: &str) -> Result<bool, String> {
    let target = state
        .imported_accessories
        .iter()
        .find(|a| a.id == acc_entry_id)
        .cloned();
    let Some(removed) = target else {
        return Ok(false);
    };
    state.imported_accessories.retain(|a| a.id != acc_entry_id);
    if removed.has_custom_image {
        delete_thumb(&format!("acc-custom-{}", removed.id));
    }

    // Unequip from active_accessories if currently worn
    if let Some(obj) = state.active_accessories.as_object_mut() {
        let slot = removed.slot.as_str();
        if removed.has_custom_image {
            if let Some(meta) = obj.get_mut("customSlotMeta").and_then(|v| v.as_object_mut()) {
                meta.remove(slot);
            }
        } else if slot == "headset" {
            obj.insert("headset".to_string(), serde_json::Value::Bool(false));
        } else if obj.get(slot).and_then(|v| v.as_str()) == Some(removed.accessory_id.as_str()) {
            obj.insert(slot.to_string(), serde_json::Value::Null);
        }
    }
    save_wardrobe_state(state)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_single_accessory_equips_without_duplicating_or_wiping_other_slots() {
        let mut state = WardrobeState::default();
        // Start with face accessory already worn
        state.active_accessories = serde_json::json!({
            "headTop": null,
            "face": "pixel-shades",
            "neck": null,
            "headset": false
        });
        let hat = serde_json::json!({
            "slot": "headTop",
            "accessoryId": "witch-hat",
            "name": "星夜小巫师帽",
            "color": "#2d214a",
            "accent": "#f5c842",
            "dimensions": ["3d", "2d"]
        });
        let res = import_single_accessory_in_memory(&mut state, hat.clone(), true).expect("import should succeed");
        assert_eq!(res.accessory.accessory_id, "witch-hat");
        assert_eq!(state.imported_accessories.len(), 2); // 3d + 2d
        assert_eq!(state.active_accessories["headTop"], "witch-hat");
        assert_eq!(state.active_accessories["face"], "pixel-shades"); // preserved!

        // Re-importing same accessory should deduplicate instead of adding duplicates
        let _ = import_single_accessory_in_memory(&mut state, hat, true).expect("re-import should succeed");
        assert_eq!(state.imported_accessories.len(), 2);
    }

    #[test]
    fn reimporting_remix_does_not_duplicate_existing_accessories_and_separates_2d_3d() {
        let mut state = WardrobeState::default();
        let acc1 = serde_json::json!({
            "headTop": "witch-hat",
            "headTopColor": "#2d214a",
            "face": "pixel-shades",
            "neck": "red-bowtie",
            "customSlotAccessories": {
                "headset": { "id": "c1", "slot": "headset", "name": "自制耳麦", "dataUrl": "data:image/png;base64,AAAA" }
            }
        });
        extract_accessories_into_wardrobe(&mut state, "fox-3d", "3d", &acc1, 100);
        assert_eq!(state.imported_accessories.len(), 4);

        // Remix import in 3D with different hat color + enlarged shades + same custom image should NOT duplicate any item
        let acc2 = serde_json::json!({
            "headTop": "witch-hat",
            "headTopColor": "#ff5566",
            "face": "pixel-shades",
            "neck": "red-bowtie",
            "transforms": { "face": { "x": 0.12, "y": -0.08, "scale": 1.35 } },
            "customSlotAccessories": {
                "headset": { "id": "c2", "slot": "headset", "name": "自制耳麦二创", "dataUrl": "data:image/png;base64,AAAA" }
            }
        });
        extract_accessories_into_wardrobe(&mut state, "fox-remix-3d", "3d", &acc2, 200);
        assert_eq!(state.imported_accessories.len(), 4);

        // Importing the 2D version keeps 2D accessories cleanly separate from 3D
        extract_accessories_into_wardrobe(&mut state, "fox-2d", "2d", &acc1, 300);
        assert_eq!(state.imported_accessories.len(), 8);

        // Syncing adjusted sunglasses transform updates the 3D pixel-shades entry in place
        state.active_accessories = serde_json::json!({
            "face": "pixel-shades",
            "transforms": { "face": { "x": 0.2, "y": 0.1, "scale": 1.4 } }
        });
        sync_adjusted_accessories(&mut state, "fox-remix-3d", "3d", false);
        let shades_3d = state
            .imported_accessories
            .iter()
            .find(|a| a.slot == "face" && a.accessory_id == "pixel-shades" && a.dimension.as_deref() == Some("3d"))
            .expect("3d pixel-shades should exist");
        assert_eq!(
            shades_3d.transform.as_ref().and_then(|t| t.get("scale")).and_then(|v| v.as_f64()),
            Some(1.4)
        );
    }

    #[test]
    fn thumb_key_sanitization_and_validation_rejects_bad_inputs() {
        assert_eq!(sanitize_thumb_key("cat-3d-Black_01!../"), "cat-3d-black_01");
        assert!(save_thumb_data_url("cat-3d-test", "data:image/svg+xml,<svg/>").is_err());
        assert!(save_thumb_data_url("///", "data:image/webp;base64,AA==").is_err());
    }

    #[test]
    fn imported_skin_deserializes_legacy_entries_without_has_custom_parts_3d() {
        let legacy = serde_json::json!({
            "id": "plaza-demo-2d",
            "shortCode": "KC2D-DEMO01",
            "name": "旧版小猫",
            "skin": {
                "id": "plaza-demo-2d",
                "name": "旧版小猫",
                "furColor": "#141314",
                "eyeColorTop": "#d4f044",
                "eyeColorBottom": "#a8c030"
            },
            "hasCustomParts2D": true
        });
        let parsed: WardrobeImportedSkin = serde_json::from_value(legacy).expect("legacy json should parse");
        assert!(parsed.has_custom_parts_2d);
        assert!(!parsed.has_custom_parts_3d);

        // Verify serde emits exact camelCase+D keys matching TypeScript (`hasCustomParts2D` / `hasCustomParts3D`)
        let serialized = serde_json::to_value(&parsed).expect("serialize should succeed");
        assert_eq!(serialized.get("hasCustomParts2D").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(serialized.get("hasCustomParts3D").and_then(|v| v.as_bool()), Some(false));
    }
}
