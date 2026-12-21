use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderTargetBlendState")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderTargetBlendState", feature = "UnityEngine+Rendering+RenderTargetBlendState")]
    struct RenderTargetBlendState {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::RenderTargetBlendState>,
        }
        fields {
            pub m_WriteMask: u8,
            pub m_SourceColorBlendMode: u8,
            pub m_DestinationColorBlendMode: u8,
            pub m_SourceAlphaBlendMode: u8,
            pub m_DestinationAlphaBlendMode: u8,
            pub m_ColorBlendOperation: u8,
            pub m_AlphaBlendOperation: u8,
            pub m_Padding: u8,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RenderTargetBlendState0(other: crate::UnityEngine::Rendering::RenderTargetBlendState) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(writeMask: crate::UnityEngine::Rendering::ColorWriteMask, sourceColorBlendMode: crate::UnityEngine::Rendering::BlendMode, destinationColorBlendMode: crate::UnityEngine::Rendering::BlendMode, sourceAlphaBlendMode: crate::UnityEngine::Rendering::BlendMode, destinationAlphaBlendMode: crate::UnityEngine::Rendering::BlendMode, colorBlendOperation: crate::UnityEngine::Rendering::BlendOp, alphaBlendOperation: crate::UnityEngine::Rendering::BlendOp) = ".ctor";
            static fn get_defaultValue() -> crate::UnityEngine::Rendering::RenderTargetBlendState;
        }
    }
}
