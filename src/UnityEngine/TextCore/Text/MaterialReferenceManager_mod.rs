use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+MaterialReferenceManager")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "MaterialReferenceManager", feature = "UnityEngine+TextCore+Text+MaterialReferenceManager")]
    class MaterialReferenceManager: __il::Il2CppObject {
        fields {
            pub m_FontMaterialReferenceLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Material>>>,
            pub m_FontAssetReferenceLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>,
            pub m_SpriteAssetReferenceLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>>,
            pub m_ColorGradientReferenceLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::TextCore::Text::TextColorGradient>>>,
        }
        methods {
            static fn AddColorGradientPreset(hashCode: i32, spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::TextColorGradient>);
            inst fn AddColorGradientPreset_Internal(hashCode: i32, spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::TextColorGradient>);
            static fn AddFontAsset(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
            inst fn AddFontAssetInternal(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
            static fn AddFontMaterial(hashCode: i32, material: __il::Gc<crate::UnityEngine::Material>);
            inst fn AddFontMaterialInternal(hashCode: i32, material: __il::Gc<crate::UnityEngine::Material>);
            static fn AddSpriteAsset(hashCode: i32, spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>);
            inst fn AddSpriteAssetInternal(hashCode: i32, spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>);
            ctor fn New();
            static fn TryGetColorGradientPreset(hashCode: i32, gradientPreset: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextColorGradient>>) -> bool;
            inst fn TryGetColorGradientPresetInternal(hashCode: i32, gradientPreset: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextColorGradient>>) -> bool;
            static fn TryGetFontAsset(hashCode: i32, fontAsset: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>) -> bool;
            inst fn TryGetFontAssetInternal(hashCode: i32, fontAsset: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>) -> bool;
            static fn TryGetMaterial(hashCode: i32, material: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>) -> bool;
            inst fn TryGetMaterialInternal(hashCode: i32, material: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>) -> bool;
            static fn TryGetSpriteAsset(hashCode: i32, spriteAsset: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>) -> bool;
            inst fn TryGetSpriteAssetInternal(hashCode: i32, spriteAsset: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>) -> bool;
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::TextCore::Text::MaterialReferenceManager>;
        }
    }
}
