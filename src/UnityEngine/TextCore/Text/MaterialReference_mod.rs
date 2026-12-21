use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+MaterialReference")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "MaterialReference", feature = "UnityEngine+TextCore+Text+MaterialReference")]
    struct MaterialReference {
        fields {
            pub index: i32,
            pub fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            pub spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub isFallbackMaterial: bool,
            pub fallbackMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub padding: f32,
            pub referenceCount: i32,
        }
        methods {
            static fn AddMaterialReference_FontAsset0(material: __il::Gc<crate::UnityEngine::Material>, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>, materialReferences: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::MaterialReference>>>, materialReferenceIndexLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> i32 = "AddMaterialReference";
            static fn AddMaterialReference_SpriteAsset1(material: __il::Gc<crate::UnityEngine::Material>, spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>, materialReferences: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::MaterialReference>>>, materialReferenceIndexLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> i32 = "AddMaterialReference";
            inst fn _ctor(index: i32, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>, spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>, material: __il::Gc<crate::UnityEngine::Material>, padding: f32) = ".ctor";
        }
    }
}
