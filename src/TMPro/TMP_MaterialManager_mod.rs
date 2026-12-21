use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_MaterialManager")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_MaterialManager", feature = "TMPro+TMP_MaterialManager")]
    class TMP_MaterialManager: __il::Il2CppObject {
        types {
            #[cfg(feature = "TMPro+TMP_MaterialManager+FallbackMaterial")]
            pub FallbackMaterial = crate::TMPro::TMP_MaterialManager_FallbackMaterial;
            #[cfg(feature = "TMPro+TMP_MaterialManager+MaskingMaterial")]
            pub MaskingMaterial = crate::TMPro::TMP_MaterialManager_MaskingMaterial;
        }
        methods {
            static fn AddFallbackMaterialReference(targetMaterial: __il::Gc<crate::UnityEngine::Material>);
            static fn AddMaskingMaterial(baseMaterial: __il::Gc<crate::UnityEngine::Material>, stencilMaterial: __il::Gc<crate::UnityEngine::Material>, stencilID: i32);
            static fn CleanupFallbackMaterials();
            static fn ClearMaterials();
            static fn CopyMaterialPresetProperties(source: __il::Gc<crate::UnityEngine::Material>, destination: __il::Gc<crate::UnityEngine::Material>);
            static fn FindRootSortOverrideCanvas(start: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::Transform>;
            static fn GetBaseMaterial(stencilMaterial: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            static fn GetFallbackMaterial_Material1(sourceMaterial: __il::Gc<crate::UnityEngine::Material>, targetMaterial: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material> = "GetFallbackMaterial";
            static fn GetFallbackMaterial_TMP_FontAsset_i32_0(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, sourceMaterial: __il::Gc<crate::UnityEngine::Material>, atlasIndex: i32) -> __il::Gc<crate::UnityEngine::Material> = "GetFallbackMaterial";
            static fn GetMaterialForRendering(graphic: __il::Gc<crate::UnityEngine::UI::MaskableGraphic>, baseMaterial: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            static fn GetStencilID(obj: __il::Gc<crate::UnityEngine::GameObject>) -> i32;
            static fn GetStencilMaterial(baseMaterial: __il::Gc<crate::UnityEngine::Material>, stencilID: i32) -> __il::Gc<crate::UnityEngine::Material>;
            static fn OnPreRender();
            static fn ReleaseBaseMaterial(baseMaterial: __il::Gc<crate::UnityEngine::Material>);
            static fn ReleaseFallbackMaterial(fallbackMaterial: __il::Gc<crate::UnityEngine::Material>);
            static fn ReleaseStencilMaterial(stencilMaterial: __il::Gc<crate::UnityEngine::Material>);
            static fn RemoveFallbackMaterialReference(targetMaterial: __il::Gc<crate::UnityEngine::Material>);
            static fn RemoveStencilMaterial(stencilMaterial: __il::Gc<crate::UnityEngine::Material>);
            static fn SetStencil(material: __il::Gc<crate::UnityEngine::Material>, stencilID: i32) -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_MaterialManager+FallbackMaterial")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_MaterialManager/FallbackMaterial", feature = "TMPro+TMP_MaterialManager+FallbackMaterial")]
    class TMP_MaterialManager_FallbackMaterial: __il::Il2CppObject {
        fields {
            pub fallbackID: i64,
            pub sourceMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub sourceMaterialCRC: i32,
            pub fallbackMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub count: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_MaterialManager+MaskingMaterial")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_MaterialManager/MaskingMaterial", feature = "TMPro+TMP_MaterialManager+MaskingMaterial")]
    class TMP_MaterialManager_MaskingMaterial: __il::Il2CppObject {
        fields {
            pub baseMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub stencilMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub count: i32,
            pub stencilID: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
