use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+StencilStateData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "StencilStateData", feature = "UnityEngine+Rendering+Universal+StencilStateData")]
    class StencilStateData: __il::Il2CppObject {
        fields {
            pub overrideStencilState: bool,
            pub stencilReference: i32,
            pub stencilCompareFunction: crate::UnityEngine::Rendering::CompareFunction,
            pub passOperation: crate::UnityEngine::Rendering::StencilOp,
            pub failOperation: crate::UnityEngine::Rendering::StencilOp,
            pub zFailOperation: crate::UnityEngine::Rendering::StencilOp,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
