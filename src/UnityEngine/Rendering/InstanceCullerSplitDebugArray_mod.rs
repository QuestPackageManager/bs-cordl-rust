use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullerSplitDebugArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCullerSplitDebugArray", feature = "UnityEngine+Rendering+InstanceCullerSplitDebugArray")]
    struct InstanceCullerSplitDebugArray {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Info: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceCullerSplitDebugArray_Info>,
            pub m_Counters: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_CounterSync: crate::Unity::Collections::NativeQueue_1<crate::Unity::Jobs::JobHandle>,
        }
        consts {
            MaxSplitCount: i32 = 64i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+InstanceCullerSplitDebugArray+Info")]
            pub Info = crate::UnityEngine::Rendering::InstanceCullerSplitDebugArray_Info;
        }
        methods {
            inst fn AddSync(baseIndex: i32, jobHandle: crate::Unity::Jobs::JobHandle);
            inst fn Dispose();
            inst fn Init();
            inst fn MoveToDebugStatsAndClear(debugStats: __il::Gc<crate::UnityEngine::Rendering::DebugRendererBatcherStats>);
            inst fn TryAddSplits(viewType: crate::UnityEngine::Rendering::BatchCullingViewType, viewInstanceID: i32, splitCount: i32) -> i32;
            inst fn get_Counters() -> crate::Unity::Collections::NativeArray_1<i32>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullerSplitDebugArray+Info")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCullerSplitDebugArray/Info", feature = "UnityEngine+Rendering+InstanceCullerSplitDebugArray+Info")]
    struct InstanceCullerSplitDebugArray_Info {
        fields {
            pub viewType: crate::UnityEngine::Rendering::BatchCullingViewType,
            pub viewInstanceID: i32,
            pub splitIndex: i32,
        }
    }
}
