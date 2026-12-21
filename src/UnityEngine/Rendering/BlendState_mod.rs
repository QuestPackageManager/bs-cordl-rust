use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BlendState")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BlendState", feature = "UnityEngine+Rendering+BlendState")]
    struct BlendState {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::BlendState>,
        }
        fields {
            pub m_BlendState0: crate::UnityEngine::Rendering::RenderTargetBlendState,
            pub m_BlendState1: crate::UnityEngine::Rendering::RenderTargetBlendState,
            pub m_BlendState2: crate::UnityEngine::Rendering::RenderTargetBlendState,
            pub m_BlendState3: crate::UnityEngine::Rendering::RenderTargetBlendState,
            pub m_BlendState4: crate::UnityEngine::Rendering::RenderTargetBlendState,
            pub m_BlendState5: crate::UnityEngine::Rendering::RenderTargetBlendState,
            pub m_BlendState6: crate::UnityEngine::Rendering::RenderTargetBlendState,
            pub m_BlendState7: crate::UnityEngine::Rendering::RenderTargetBlendState,
            pub m_SeparateMRTBlendStates: u8,
            pub m_AlphaToMask: u8,
            pub m_Padding: i16,
        }
        methods {
            inst fn Equals_BlendState0(other: crate::UnityEngine::Rendering::BlendState) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(separateMRTBlend: bool, alphaToMask: bool) = ".ctor";
            static fn get_defaultValue() -> crate::UnityEngine::Rendering::BlendState;
            inst fn set_blendState0(value: crate::UnityEngine::Rendering::RenderTargetBlendState);
        }
    }
}
