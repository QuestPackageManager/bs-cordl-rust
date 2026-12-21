use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+MaterialReferenceManager")]
cordl_type! {
    #[il2cpp("TMPro", "MaterialReferenceManager", feature = "TMPro+MaterialReferenceManager")]
    class MaterialReferenceManager: __il::Il2CppObject {
        fields {
            pub m_FontMaterialReferenceLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Material>>>,
            pub m_FontAssetReferenceLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::TMPro::TMP_FontAsset>>>,
            pub m_SpriteAssetReferenceLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::TMPro::TMP_SpriteAsset>>>,
            pub m_ColorGradientReferenceLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::TMPro::TMP_ColorGradient>>>,
        }
        methods {
            static fn AddColorGradientPreset(hashCode: i32, spriteAsset: __il::Gc<crate::TMPro::TMP_ColorGradient>);
            inst fn AddColorGradientPreset_Internal(hashCode: i32, spriteAsset: __il::Gc<crate::TMPro::TMP_ColorGradient>);
            static fn AddFontAsset(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn AddFontAssetInternal(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            static fn AddFontMaterial(hashCode: i32, material: __il::Gc<crate::UnityEngine::Material>);
            inst fn AddFontMaterialInternal(hashCode: i32, material: __il::Gc<crate::UnityEngine::Material>);
            inst fn AddSpriteAssetInternal_TMP_SpriteAsset0(spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>) = "AddSpriteAssetInternal";
            inst fn AddSpriteAssetInternal_i32_TMP_SpriteAsset1(hashCode: i32, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>) = "AddSpriteAssetInternal";
            static fn AddSpriteAsset_TMP_SpriteAsset0(spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>) = "AddSpriteAsset";
            static fn AddSpriteAsset_i32_TMP_SpriteAsset1(hashCode: i32, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>) = "AddSpriteAsset";
            inst fn Contains_TMP_FontAsset0(font: __il::Gc<crate::TMPro::TMP_FontAsset>) -> bool = "Contains";
            inst fn Contains_TMP_SpriteAsset1(sprite: __il::Gc<crate::TMPro::TMP_SpriteAsset>) -> bool = "Contains";
            ctor fn New();
            static fn TryGetColorGradientPreset(hashCode: i32, gradientPreset: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_ColorGradient>>) -> bool;
            inst fn TryGetColorGradientPresetInternal(hashCode: i32, gradientPreset: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_ColorGradient>>) -> bool;
            static fn TryGetFontAsset(hashCode: i32, fontAsset: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_FontAsset>>) -> bool;
            inst fn TryGetFontAssetInternal(hashCode: i32, fontAsset: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_FontAsset>>) -> bool;
            static fn TryGetMaterial(hashCode: i32, material: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>) -> bool;
            inst fn TryGetMaterialInternal(hashCode: i32, material: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>) -> bool;
            static fn TryGetSpriteAsset(hashCode: i32, spriteAsset: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_SpriteAsset>>) -> bool;
            inst fn TryGetSpriteAssetInternal(hashCode: i32, spriteAsset: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_SpriteAsset>>) -> bool;
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::TMPro::MaterialReferenceManager>;
        }
    }
}
