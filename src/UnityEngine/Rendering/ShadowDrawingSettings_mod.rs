use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShadowDrawingSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShadowDrawingSettings", feature = "UnityEngine+Rendering+ShadowDrawingSettings")]
    struct ShadowDrawingSettings {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::ShadowDrawingSettings>,
        }
        fields {
            pub m_CullingResults: crate::UnityEngine::Rendering::CullingResults,
            pub m_LightIndex: i32,
            pub m_SplitIndex: i32,
            pub m_UseRenderingLayerMaskTest: i32,
            pub m_BatchLayerMask: u32,
            pub m_SplitData: crate::UnityEngine::Rendering::ShadowSplitData,
            pub m_ObjectsFilter: crate::UnityEngine::ShadowObjectsFilter,
            pub m_ProjectionType: crate::UnityEngine::Rendering::BatchCullingProjectionType,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ShadowDrawingSettings0(other: crate::UnityEngine::Rendering::ShadowDrawingSettings) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(cullingResults: crate::UnityEngine::Rendering::CullingResults, lightIndex: i32) = ".ctor";
            inst fn set_useRenderingLayerMaskTest(value: bool);
        }
    }
}
