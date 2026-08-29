use std::sync::LazyLock;

use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
};
use serde::Deserialize;

pub struct RonAssetsPlugin;

impl Plugin for RonAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset_loader::<StandardMaterialLoader>();
    }
}

#[derive(TypePath, Deserialize)]
struct StandardMaterialProxy {
    #[serde(default = "StandardMaterialProxy::default_base_color")]
    base_color: Color,
    #[serde(default = "StandardMaterialProxy::default_perceptual_roughness")]
    perceptual_roughness: f32,
}

impl StandardMaterialProxy {
    fn default_standard_material() -> &'static StandardMaterial {
        static DEFAULT: LazyLock<StandardMaterial> = LazyLock::new(|| StandardMaterial::default());
        &DEFAULT
    }

    fn default_base_color() -> Color {
        Self::default_standard_material().base_color
    }

    fn default_perceptual_roughness() -> f32 {
        Self::default_standard_material().perceptual_roughness
    }
}

#[derive(TypePath, Default)]
struct StandardMaterialLoader;

impl AssetLoader for StandardMaterialLoader {
    type Asset = StandardMaterial;

    type Settings = ();

    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let proxy = ron::de::from_bytes::<StandardMaterialProxy>(&bytes)?;

        let material = StandardMaterial {
            base_color: proxy.base_color,
            perceptual_roughness: proxy.perceptual_roughness,
            ..default()
        };

        Ok(material)
    }

    fn extensions(&self) -> &[&str] {
        &["ron"]
    }
}
