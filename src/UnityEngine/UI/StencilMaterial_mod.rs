use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+StencilMaterial")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "StencilMaterial", feature = "UnityEngine+UI+StencilMaterial")]
    class StencilMaterial: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UI+StencilMaterial+MatEntry")]
            pub MatEntry = crate::UnityEngine::UI::StencilMaterial_MatEntry;
        }
        methods {
            static fn Add_Material_i32_0(baseMat: __il::Gc<crate::UnityEngine::Material>, stencilID: i32) -> __il::Gc<crate::UnityEngine::Material> = "Add";
            static fn Add_StencilOp_CompareFunction_ColorWriteMask1(baseMat: __il::Gc<crate::UnityEngine::Material>, stencilID: i32, operation: crate::UnityEngine::Rendering::StencilOp, compareFunction: crate::UnityEngine::Rendering::CompareFunction, colorWriteMask: crate::UnityEngine::Rendering::ColorWriteMask) -> __il::Gc<crate::UnityEngine::Material> = "Add";
            static fn Add_StencilOp_CompareFunction_ColorWriteMask_i32_i32_2(baseMat: __il::Gc<crate::UnityEngine::Material>, stencilID: i32, operation: crate::UnityEngine::Rendering::StencilOp, compareFunction: crate::UnityEngine::Rendering::CompareFunction, colorWriteMask: crate::UnityEngine::Rendering::ColorWriteMask, readMask: i32, writeMask: i32) -> __il::Gc<crate::UnityEngine::Material> = "Add";
            static fn ClearAll();
            static fn LogWarningWhenNotInBatchmode(warning: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::UnityEngine::Object>);
            static fn Remove(customMat: __il::Gc<crate::UnityEngine::Material>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+StencilMaterial+MatEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "StencilMaterial/MatEntry", feature = "UnityEngine+UI+StencilMaterial+MatEntry")]
    class StencilMaterial_MatEntry: __il::Il2CppObject {
        fields {
            pub baseMat: __il::Gc<crate::UnityEngine::Material>,
            pub customMat: __il::Gc<crate::UnityEngine::Material>,
            pub count: i32,
            pub stencilId: i32,
            pub operation: crate::UnityEngine::Rendering::StencilOp,
            pub compareFunction: crate::UnityEngine::Rendering::CompareFunction,
            pub readMask: i32,
            pub writeMask: i32,
            pub useAlphaClip: bool,
            pub colorMask: crate::UnityEngine::Rendering::ColorWriteMask,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
