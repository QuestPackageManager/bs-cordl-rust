use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+MaterialManager")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "MaterialManager", feature = "UnityEngine+TextCore+Text+MaterialManager")]
    class MaterialManager: __il::Il2CppObject {
        methods {
            static fn CopyMaterialPresetProperties(source: __il::Gc<crate::UnityEngine::Material>, destination: __il::Gc<crate::UnityEngine::Material>);
            static fn GetFallbackMaterial_FontAsset_i32_1(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>, sourceMaterial: __il::Gc<crate::UnityEngine::Material>, atlasIndex: i32) -> __il::Gc<crate::UnityEngine::Material> = "GetFallbackMaterial";
            static fn GetFallbackMaterial_Material0(sourceMaterial: __il::Gc<crate::UnityEngine::Material>, targetMaterial: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material> = "GetFallbackMaterial";
        }
    }
}
