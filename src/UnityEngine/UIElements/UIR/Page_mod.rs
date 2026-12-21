use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Page")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Page", feature = "UnityEngine+UIElements+UIR+Page")]
    class Page: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _disposed_k__BackingField: bool,
            pub vertices: __il::Gc<crate::UnityEngine::UIElements::UIR::Page_DataSet_1<crate::UnityEngine::UIElements::Vertex>>,
            pub indices: __il::Gc<crate::UnityEngine::UIElements::UIR::Page_DataSet_1<u16>>,
            pub next: __il::Gc<crate::UnityEngine::UIElements::UIR::Page>,
            pub framesEmpty: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+Page+DataSet_1")]
            pub DataSet_1<T> = crate::UnityEngine::UIElements::UIR::Page_DataSet_1<T>;
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New(vertexMaxCount: u32, indexMaxCount: u32, maxQueuedFrameCount: u32, mockPage: bool);
            inst fn _ctor(vertexMaxCount: u32, indexMaxCount: u32, maxQueuedFrameCount: u32, mockPage: bool) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn get_isEmpty() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Page+DataSet_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Page/DataSet`1", feature = "UnityEngine+UIElements+UIR+Page+DataSet_1")]
    class Page_DataSet_1<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _disposed_k__BackingField: bool,
            pub gpuData: __il::Gc<crate::UnityEngine::UIElements::UIR::Utility_GPUBuffer_1<T>>,
            pub cpuData: crate::Unity::Collections::NativeArray_1<T>,
            pub updateRanges: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::UIElements::UIR::GfxUpdateBufferRange>,
            pub allocator: __il::Gc<crate::UnityEngine::UIElements::UIR::GPUBufferAllocator>,
            pub m_UpdateRangePoolSize: u32,
            pub m_ElemStride: u32,
            pub m_UpdateRangeMin: u32,
            pub m_UpdateRangeMax: u32,
            pub m_UpdateRangesEnqueued: u32,
            pub m_UpdateRangesBatchStart: u32,
            pub m_UpdateRangesSaturated: bool,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn HasMappedBufferRange() -> bool;
            ctor fn New(bufferType: crate::UnityEngine::UIElements::UIR::Utility_GPUBufferType, totalCount: u32, maxQueuedFrameCount: u32, updateRangePoolSize: u32, mockBuffer: bool);
            inst fn RegisterUpdate(start: u32, _cordl_size: u32);
            inst fn ResetUpdateState();
            inst fn SendFullRange();
            inst fn SendPartialRanges();
            inst fn SendUpdates();
            inst fn _ctor(bufferType: crate::UnityEngine::UIElements::UIR::Utility_GPUBufferType, totalCount: u32, maxQueuedFrameCount: u32, updateRangePoolSize: u32, mockBuffer: bool) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
