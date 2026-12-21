use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RasterState")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RasterState", feature = "UnityEngine+Rendering+RasterState")]
    struct RasterState {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::RasterState>,
        }
        fields {
            pub m_CullingMode: crate::UnityEngine::Rendering::CullMode,
            pub m_OffsetUnits: i32,
            pub m_OffsetFactor: f32,
            pub m_DepthClip: u8,
            pub m_Conservative: u8,
            pub m_Padding1: u8,
            pub m_Padding2: u8,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RasterState0(other: crate::UnityEngine::Rendering::RasterState) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(cullingMode: crate::UnityEngine::Rendering::CullMode, offsetUnits: i32, offsetFactor: f32, depthClip: bool) = ".ctor";
        }
    }
}
