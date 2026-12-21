use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShadowSplitData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShadowSplitData", feature = "UnityEngine+Rendering+ShadowSplitData")]
    struct ShadowSplitData {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::ShadowSplitData>,
        }
        fields {
            pub m_CullingPlaneCount: i32,
            pub m_CullingPlanes: crate::UnityEngine::Rendering::ShadowSplitData__m_CullingPlanes_e__FixedBuffer,
            pub m_CullingSphere: crate::UnityEngine::Vector4,
            pub m_ShadowCascadeBlendCullingFactor: f32,
            pub m_CullingNearPlane: f32,
            pub m_CullingMatrix: crate::UnityEngine::Matrix4x4,
        }
        consts {
            k_MaximumCullingPlaneCount: i32 = 10i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ShadowSplitData+_m_CullingPlanes_e__FixedBuffer")]
            pub _m_CullingPlanes_e__FixedBuffer = crate::UnityEngine::Rendering::ShadowSplitData__m_CullingPlanes_e__FixedBuffer;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ShadowSplitData0(other: crate::UnityEngine::Rendering::ShadowSplitData) -> bool = "Equals";
            inst fn GetCullingPlane(index: i32) -> crate::UnityEngine::Plane;
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_cullingPlaneCount() -> i32;
            inst fn get_cullingSphere() -> crate::UnityEngine::Vector4;
            inst fn set_shadowCascadeBlendCullingFactor(value: f32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ShadowSplitData+_m_CullingPlanes_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShadowSplitData/<m_CullingPlanes>e__FixedBuffer", feature = "UnityEngine+Rendering+ShadowSplitData+_m_CullingPlanes_e__FixedBuffer")]
    struct ShadowSplitData__m_CullingPlanes_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<159, u8>,
        }
    }
}
