use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderStateBlock")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderStateBlock", feature = "UnityEngine+Rendering+RenderStateBlock")]
    struct RenderStateBlock {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::RenderStateBlock>,
        }
        fields {
            pub m_BlendState: crate::UnityEngine::Rendering::BlendState,
            pub m_RasterState: crate::UnityEngine::Rendering::RasterState,
            pub m_DepthState: crate::UnityEngine::Rendering::DepthState,
            pub m_StencilState: crate::UnityEngine::Rendering::StencilState,
            pub m_StencilReference: i32,
            pub m_Mask: crate::UnityEngine::Rendering::RenderStateMask,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RenderStateBlock0(other: crate::UnityEngine::Rendering::RenderStateBlock) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(mask: crate::UnityEngine::Rendering::RenderStateMask) = ".ctor";
            inst fn get_depthState() -> crate::UnityEngine::Rendering::DepthState;
            inst fn get_mask() -> crate::UnityEngine::Rendering::RenderStateMask;
            inst fn get_stencilReference() -> i32;
            inst fn get_stencilState() -> crate::UnityEngine::Rendering::StencilState;
            inst fn set_blendState(value: crate::UnityEngine::Rendering::BlendState);
            inst fn set_depthState(value: crate::UnityEngine::Rendering::DepthState);
            inst fn set_mask(value: crate::UnityEngine::Rendering::RenderStateMask);
            inst fn set_rasterState(value: crate::UnityEngine::Rendering::RasterState);
            inst fn set_stencilReference(value: i32);
            inst fn set_stencilState(value: crate::UnityEngine::Rendering::StencilState);
        }
    }
}
