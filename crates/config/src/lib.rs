use std::{fmt, fs, marker::PhantomData};
use bevy::prelude::{KeyCode, Resource};
use serde::{ de::{MapAccess, Visitor}, ser::SerializeMap, Deserialize, Deserializer, Serialize};
use anyhow::Result;


#[derive(Debug, Serialize, Deserialize, Resource)]
pub struct KeyBoardConfig {
    pub forward: KeyCode,
    pub backward: KeyCode,
    pub left: KeyCode,
    pub right: KeyCode,
    pub jump: KeyCode,
    pub open_inventory: KeyCode,
    pub rotate_icon: KeyCode,
    pub bind_slots: BindSlots,
}

#[derive(Debug)]
pub struct BindSlots(pub [KeyCode; 9]);



impl Serialize for BindSlots {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer {
            let mut map = serializer.serialize_map(Some(self.0.len()))?;
            for (i, keycode) in self.0.iter().enumerate() {
                let key = format!("bind_{}", i);
                map.serialize_entry(&key, keycode)?;
            }
            map.end()
    }
}

impl<'de> Deserialize<'de> for BindSlots {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct BindSlotsVisitor(PhantomData<[KeyCode; 10]>);

        impl<'de> Visitor<'de> for BindSlotsVisitor {
            type Value = BindSlots;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a map with bind_0 to bind_9 keys")
            }

            #[allow(clippy::needless_range_loop)]
            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut arr = [KeyCode::KeyA; 9];
                
                for i in 0..9 {
                    arr[i] = map.next_value::<KeyCode>()?;
                    map.next_key::<String>()?; // Skip key validation for brevity
                }
                Ok(BindSlots(arr))
            }
        }

        deserializer.deserialize_map(BindSlotsVisitor(PhantomData))
    }
}

impl Default for KeyBoardConfig {
    fn default() -> Self {
        Self {
            forward: KeyCode::KeyW,
            backward: KeyCode::KeyS,
            left: KeyCode::KeyA,
            right: KeyCode::KeyD,
            jump: KeyCode::Space,
            open_inventory: KeyCode::KeyI,
            rotate_icon: KeyCode::KeyR,
            bind_slots: BindSlots([
                KeyCode::Digit1,
                KeyCode::Digit2,
                KeyCode::Digit3,
                KeyCode::Digit4,
                KeyCode::Digit5,
                KeyCode::Digit6,
                KeyCode::Digit7,
                KeyCode::Digit8,
                KeyCode::Digit9,
            ])
        }
    }
}

impl KeyBoardConfig {
    pub fn load_from_file(path: &str) -> Result<Self> {
        let contents = fs::read_to_string(path)?;
        let config: KeyBoardConfig = serde_json::from_str(&contents)?;
        Ok(config)
    }

    pub fn save_to_file(&self, path: &str) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn generate_default(path: &str) -> Self {
        let config = Self::default();
        config.save_to_file(path).unwrap();
        config
    }
}
