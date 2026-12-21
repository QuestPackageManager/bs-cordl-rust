use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+MaterialReference")]
cordl_type! {
    #[il2cpp("TMPro", "MaterialReference", feature = "TMPro+MaterialReference")]
    struct MaterialReference {
        fields {
            pub index: i32,
            pub fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>,
            pub spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub isDefaultMaterial: bool,
            pub isFallbackMaterial: bool,
            pub fallbackMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub padding: f32,
            pub referenceCount: i32,
        }
        methods {
            static fn AddMaterialReference_TMP_FontAsset0(material: __il::Gc<crate::UnityEngine::Material>, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, materialReferences: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::MaterialReference>>>, materialReferenceIndexLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> i32 = "AddMaterialReference";
            static fn AddMaterialReference_TMP_SpriteAsset1(material: __il::Gc<crate::UnityEngine::Material>, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, materialReferences: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::MaterialReference>>>, materialReferenceIndexLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> i32 = "AddMaterialReference";
            static fn Contains(materialReferences: __il::Gc<__il::Il2CppArray<crate::TMPro::MaterialReference>>, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>) -> bool;
            inst fn _ctor(index: i32, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, material: __il::Gc<crate::UnityEngine::Material>, padding: f32) = ".ctor";
        }
    }
}
