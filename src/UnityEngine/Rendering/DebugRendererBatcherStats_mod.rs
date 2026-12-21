use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugRendererBatcherStats")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugRendererBatcherStats", feature = "UnityEngine+Rendering+DebugRendererBatcherStats")]
    class DebugRendererBatcherStats: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub enabled: bool,
            pub instanceCullerStats: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceCullerViewStats>,
            pub instanceOcclusionEventStats: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceOcclusionEventStats>,
            pub occluderStats: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DebugOccluderStats>,
            pub occlusionOverlayEnabled: bool,
            pub occlusionOverlayCountVisible: bool,
            pub overrideOcclusionTestToAlwaysPass: bool,
        }
        methods {
            inst fn Dispose();
            inst fn FinalizeInstanceCullerViewStats();
            inst fn GetLastInstanceOcclusionEventStatsForView(viewIndex: i32) -> crate::UnityEngine::Rendering::InstanceOcclusionEventStats;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
