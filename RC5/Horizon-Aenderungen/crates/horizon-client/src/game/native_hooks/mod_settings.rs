use super::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// The typed values read so far, by the mod's data folder and the key: a read resolves the
/// setting and its file once, and a write (`set_setting`) forgets the key.
static READ: LazyLock<Mutex<HashMap<(PathBuf, String), mod_api::SettingValue>>> =
    LazyLock::new(Default::default);

// Horizon interpolates both values per frame and already weights thunder by rain.
// Return just the added amplitude so a zeroed uniform keeps the original motion.
fn weather_wind_boost(enabled: bool, rain: f32, thunder: f32, percent: [u8; 2]) -> f32 {
    if !enabled {
        return 0.0;
    }
    let level = |v: f32| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
    let rain = level(rain);
    let storm = level(thunder).min(rain);
    // Thunder replaces the corresponding share of rain, even for a smaller storm setting.
    ((rain - storm) * f32::from(percent[0]) + storm * f32::from(percent[1])) / 100.0
}

/// The typed reads of the settings a mod registered (`Registrar::register_setting`), for the
/// mod whose hook or part is running (`crash::current_native_mod`): a mod reads only its own.
// Native mods use these; nothing in Horizon does.
#[allow(dead_code)]
impl Game<'_> {
    /// Current atlas ids, paired in the spare lanes of the terrain uniforms.
    /// No layer is animated when UnitedLizard is absent or disabled.
    pub(in crate::game) fn plant_wind_layers(&self, rain: f32, thunder: f32) -> [u32; 12] {
        let owner = "unitedlizard";
        if !self.on(owner) || self.title.is_some() {
            return [0; 12];
        }
        let dir = self.native_data_dir(owner);
        let enabled = |key| matches!(read_typed(&dir, owner, key), Some(mod_api::SettingValue::Toggle(true)));
        // A disabled category keeps its saved strength. Only the frame sees zero.
        let percent = |key, default: u8, max: u8| -> u8 {
            match read_typed(&dir, owner, key) {
                Some(mod_api::SettingValue::Range(v)) if v.is_finite() => v.clamp(0., f64::from(max)).round() as u8,
                _ => default,
            }
        };
        let strength = |toggle, key, default| {
            if enabled(toggle) { percent(key, default, 200) } else { 0 }
        };
        let levels = [
            strength("grasswind", "grassstrength", 85),
            strength("fernwind", "fernstrength", 70),
            strength("flowerwind", "flowerstrength", 55),
            strength("leafwind", "leafstrength", 65),
        ];
        if levels == [0; 4] {
            return [0; 12];
        }
        let [grass, fern, flowers, leaves] = levels.map(|v| v != 0);
        let atlas = &self.pack.render.sprite_layers;
        // Offset by one so that zero always means disabled, even for sprite 0.
        let id = |on: bool, name: &str| {
            if !on { return 0; }
            atlas.get(name).filter(|&&n| n < 0x8000 && Some(&n) != atlas.get("minecraft:missingno"))
                .map_or(0, |n| n + 1)
        };
        [
            id(grass, "minecraft:block/short_grass") | id(fern, "minecraft:block/fern") << 16,
            id(grass, "minecraft:block/tall_grass_bottom") | id(fern, "minecraft:block/large_fern_bottom") << 16,
            id(grass, "minecraft:block/tall_grass_top") | id(fern, "minecraft:block/large_fern_top") << 16,
            id(flowers, "minecraft:block/poppy") | id(flowers, "minecraft:block/dandelion") << 16,
            id(leaves, "minecraft:block/oak_leaves") | id(leaves, "minecraft:block/birch_leaves") << 16,
            id(leaves, "minecraft:block/spruce_leaves") | id(leaves, "minecraft:block/jungle_leaves") << 16,
            id(leaves, "minecraft:block/acacia_leaves") | id(leaves, "minecraft:block/dark_oak_leaves") << 16,
            id(leaves, "minecraft:block/mangrove_leaves") | id(leaves, "minecraft:block/cherry_leaves") << 16,
            id(leaves, "minecraft:block/pale_oak_leaves") | id(leaves, "minecraft:block/azalea_leaves") << 16,
            id(leaves, "minecraft:block/flowering_azalea_leaves") | id(leaves, "minecraft:block/azalea_leaves_flowers") << 16,
            u32::from_le_bytes(levels),
            weather_wind_boost(
                enabled("weatherwind") && self.can_have_weather(), rain, thunder,
                [percent("rainboost", 30, 100), percent("stormboost", 65, 100)],
            ).to_bits(),
        ]
    }
    /// The calling mod's setting `key` as kept in its data folder, or its default.
    fn own_setting(&self, key: &str) -> Option<mod_api::SettingValue> {
        let mod_id = mod_api::content::crash::current_native_mod()?;
        read_typed(&self.native_data_dir(mod_id), mod_id, key)
    }
    /// The calling mod's toggle `key`: the player's choice, else its default.
    pub(in crate::game) fn setting_bool(&self, key: &str) -> Option<bool> {
        match self.own_setting(key)? {
            mod_api::SettingValue::Toggle(on) => Some(on),
            _ => None,
        }
    }
    /// The option the player picked for the calling mod's choice `key`, else its default.
    pub(in crate::game) fn setting_choice(&self, key: &str) -> Option<u32> {
        match self.own_setting(key)? {
            mod_api::SettingValue::Choice(index) => u32::try_from(index).ok(),
            _ => None,
        }
    }
    /// The calling mod's range `key`, or its default.
    pub(in crate::game) fn setting_f64(&self, key: &str) -> Option<f64> {
        match self.own_setting(key)? {
            mod_api::SettingValue::Range(value) => Some(value),
            _ => None,
        }
    }
    /// The calling mod's old `horizon-extras.txt` settings, when it is the official mod that
    /// took over an extra (`extras::MOVED_KEYS`); the file sits beside `options.txt`.
    pub(in crate::game) fn official_extra_settings(&self) -> Vec<(String, String)> {
        let Some(mod_id) = mod_api::content::crash::current_native_mod() else {
            return Vec::new();
        };
        let options = Self::options_path();
        let Some(dir) = options.parent() else {
            return Vec::new();
        };
        horizon_client::extras::Extras::moved_settings_in(dir, mod_id)
    }
    /// The calling mod's colour `key`, `0xRRGGBB`, or its default.
    pub(in crate::game) fn setting_color(&self, key: &str) -> Option<u32> {
        match self.own_setting(key)? {
            mod_api::SettingValue::Color(rgb) => Some(rgb),
            _ => None,
        }
    }
}

// All raw file access goes through the registered owner/key boundary.
pub(super) fn read_raw(dir: &Path, owner: &str, key: &str) -> Option<String> {
    mod_api::__private::setting(owner, key)?;
    horizon_world::native_load_context::read_setting(dir, key)
}
pub(super) fn store(dir: &Path, owner: &str, key: &str, value: &str) -> bool {
    if mod_api::__private::setting(owner, key).is_none() {
        return false;
    }
    if fs::create_dir_all(dir)
        .and_then(|()| fs::write(dir.join(key), value))
        .is_err()
    {
        return false;
    }
    if let Ok(mut read) = READ.lock() {
        read.remove(&(dir.to_path_buf(), key.to_owned()));
    }
    true
}
fn read_typed(dir: &Path, owner: &str, key: &str) -> Option<mod_api::SettingValue> {
    let at = (dir.to_path_buf(), key.to_owned());
    if let Some(value) = READ.lock().ok()?.get(&at) {
        return Some(*value);
    }
    let spec = mod_api::__private::setting(owner, key)?;
    let value = spec.read(read_raw(dir, owner, key).as_deref());
    READ.lock().ok()?.insert(at, value);
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{Hooks, ModEntry, Registrar, RegistrationContext, SettingSpec, SettingValue};
    struct Settings;
    #[mod_api::__subscriptions]
    impl Hooks for Settings {
        fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
            r.register_setting(SettingSpec::toggle("on", "test.on", false))
                .unwrap();
        }
    }
    #[test]
    fn wind_follows_interpolated_weather() {
        let boost = |r, t| weather_wind_boost(true, r, t, [30, 65]);
        assert_eq!(weather_wind_boost(false, 1., 1., [100, 100]), 0.);
        assert_eq!(boost(0., 0.), 0.);
        assert_eq!(boost(0.5, 0.), 0.15);
        assert_eq!(boost(1., 0.), 0.30);
        assert_eq!(boost(1., 1.), 0.65);
        assert_eq!(boost(2., -1.), 0.30);
        assert_eq!(boost(f32::NAN, f32::INFINITY), 0.);
    }

    #[test]
    fn rain_and_storm_percentages_do_not_stack() {
        for pair in [[100, 0], [0, 100], [75, 15], [20, 85], [0, 0]] {
            let boost = |r, t| weather_wind_boost(true, r, t, pair);
            assert_eq!(boost(1., 0.), f32::from(pair[0]) / 100.);
            assert_eq!(boost(1., 1.), f32::from(pair[1]) / 100.);
            assert_eq!(boost(1., 0.5), f32::from(pair[0] + pair[1]) / 200.);
            assert_eq!(boost(0.5, 0.5), f32::from(pair[1]) / 200.);
        }
    }

    #[test]
    fn registered_settings_confine_files_and_cache_successful_writes() {
        let mods: mod_api::Mods = vec![ModEntry::new("a", Box::new(Settings))].into();
        mod_platform::testing::with_mods(mods.clone(), || {
            mod_platform::__private::part_tests::install_parts_fixture(&mods).unwrap();
            let root = std::env::temp_dir().join(format!("settings-carry-{}", std::process::id()));
            fs::create_dir_all(root.join("b")).unwrap();
            fs::write(root.join("b/secret"), "secret").unwrap();
            let a = root.join("a");
            assert!(!store(&a, "a", "../b/secret", "stolen"));
            assert_eq!(read_raw(&a, "a", "../b/secret"), None);
            assert_eq!(fs::read_to_string(root.join("b/secret")).unwrap(), "secret");
            assert!(store(&a, "a", "on", "true"));
            assert_eq!(read_typed(&a, "a", "on"), Some(SettingValue::Toggle(true)));
            fs::write(a.join("on"), "false").unwrap();
            assert_eq!(read_typed(&a, "a", "on"), Some(SettingValue::Toggle(true)));
            assert_eq!(
                read_typed(&root.join("other"), "a", "on"),
                Some(SettingValue::Toggle(false))
            );
            assert!(store(&a, "a", "on", "false"));
            assert_eq!(read_typed(&a, "a", "on"), Some(SettingValue::Toggle(false)));
            fs::remove_file(a.join("on")).unwrap();
            fs::create_dir(a.join("on")).unwrap();
            assert!(!store(&a, "a", "on", "true"));
            assert_eq!(read_typed(&a, "a", "on"), Some(SettingValue::Toggle(false)));
            fs::remove_dir_all(root).unwrap();
        });
    }
}
