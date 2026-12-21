use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceOcclusionEventDebugArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceOcclusionEventDebugArray", feature = "UnityEngine+Rendering+InstanceOcclusionEventDebugArray")]
    struct InstanceOcclusionEventDebugArray {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_CounterBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_PendingInfo: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<crate::UnityEngine::Rendering::InstanceOcclusionEventDebugArray_Info>,
            pub m_Requests: crate::Unity::Collections::NativeQueue_1<crate::UnityEngine::Rendering::InstanceOcclusionEventDebugArray_Request>,
            pub m_LatestInfo: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<crate::UnityEngine::Rendering::InstanceOcclusionEventDebugArray_Info>,
            pub m_LatestCounters: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_HasLatest: bool,
        }
        consts {
            InitialPassCount: i32 = 4i32;
            MaxPassCount: i32 = 64i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+InstanceOcclusionEventDebugArray+Info")]
            pub Info = crate::UnityEngine::Rendering::InstanceOcclusionEventDebugArray_Info;
            #[cfg(feature = "UnityEngine+Rendering+InstanceOcclusionEventDebugArray+Request")]
            pub Request = crate::UnityEngine::Rendering::InstanceOcclusionEventDebugArray_Request;
        }
        methods {
            inst fn Dispose();
            inst fn Init();
            inst fn MoveToDebugStatsAndClear(debugStats: __il::Gc<crate::UnityEngine::Rendering::DebugRendererBatcherStats>);
            inst fn TryAdd(viewInstanceID: i32, eventType: crate::UnityEngine::Rendering::InstanceOcclusionEventType, occluderVersion: i32, subviewMask: i32, occlusionTest: crate::UnityEngine::Rendering::OcclusionTest) -> i32;
            inst fn get_CounterBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceOcclusionEventDebugArray+Info")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceOcclusionEventDebugArray/Info", feature = "UnityEngine+Rendering+InstanceOcclusionEventDebugArray+Info")]
    struct InstanceOcclusionEventDebugArray_Info {
        fields {
            pub viewInstanceID: i32,
            pub eventType: crate::UnityEngine::Rendering::InstanceOcclusionEventType,
            pub occluderVersion: i32,
            pub subviewMask: i32,
            pub occlusionTest: crate::UnityEngine::Rendering::OcclusionTest,
        }
        methods {
            inst fn HasVersion() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceOcclusionEventDebugArray+Request")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceOcclusionEventDebugArray/Request", feature = "UnityEngine+Rendering+InstanceOcclusionEventDebugArray+Request")]
    struct InstanceOcclusionEventDebugArray_Request {
        fields {
            pub info: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<crate::UnityEngine::Rendering::InstanceOcclusionEventDebugArray_Info>,
            pub readback: crate::UnityEngine::Rendering::AsyncGPUReadbackRequest,
        }
    }
}
