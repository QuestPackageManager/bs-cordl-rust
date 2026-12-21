use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FilteringSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FilteringSettings", feature = "UnityEngine+Rendering+FilteringSettings")]
    struct FilteringSettings {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::FilteringSettings>,
        }
        fields {
            pub m_RenderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange,
            pub m_LayerMask: i32,
            pub m_RenderingLayerMask: u32,
            pub m_BatchLayerMask: u32,
            pub m_ExcludeMotionVectorObjects: i32,
            pub m_ForceAllMotionVectorObjects: i32,
            pub m_SortingLayerRange: crate::UnityEngine::Rendering::SortingLayerRange,
        }
        methods {
            inst fn Equals_FilteringSettings0(other: crate::UnityEngine::Rendering::FilteringSettings) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(renderQueueRange: crate::System::Nullable_1<crate::UnityEngine::Rendering::RenderQueueRange>, layerMask: i32, renderingLayerMask: u32, excludeMotionVectorObjects: i32) = ".ctor";
            inst fn get_renderQueueRange() -> crate::UnityEngine::Rendering::RenderQueueRange;
            static fn op_Equality(left: crate::UnityEngine::Rendering::FilteringSettings, right: crate::UnityEngine::Rendering::FilteringSettings) -> bool;
            inst fn set_batchLayerMask(value: u32);
            inst fn set_excludeMotionVectorObjects(value: bool);
            inst fn set_forceAllMotionVectorObjects(value: bool);
        }
    }
}
