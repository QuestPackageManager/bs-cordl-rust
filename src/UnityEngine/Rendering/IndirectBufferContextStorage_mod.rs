use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IndirectBufferContextStorage")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IndirectBufferContextStorage", feature = "UnityEngine+Rendering+IndirectBufferContextStorage")]
    struct IndirectBufferContextStorage {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_BufferLimits: crate::UnityEngine::Rendering::IndirectBufferLimits,
            pub m_InstanceBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_InstanceInfoBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_InstanceInfoStaging: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectInstanceInfo>,
            pub m_DispatchArgsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_DrawArgsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_DrawInfoBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_DrawInfoStaging: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectDrawInfo>,
            pub m_ContextAllocCounter: i32,
            pub m_ContextIndexFromViewID: crate::Unity::Collections::NativeHashMap_2<i32, i32>,
            pub m_Contexts: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::IndirectBufferContext>,
            pub m_ContextAllocInfo: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectBufferAllocInfo>,
            pub m_AllocationCounters: crate::Unity::Collections::NativeArray_1<i32>,
        }
        consts {
            kAllocatorCount: i32 = 2i32;
            kInstanceInfoGpuOffsetMultiplier: i32 = 2i32;
        }
        methods {
            inst fn AllocateDrawBuffers(maxDrawCount: i32);
            inst fn AllocateInstanceBuffers(maxInstanceCount: i32);
            inst fn ClearContextsAndGrowBuffers();
            inst fn CopyFromStaging(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, allocInfo: __il::ByRef<crate::UnityEngine::Rendering::IndirectBufferAllocInfo>);
            inst fn Dispose();
            inst fn FreeDrawBuffers();
            inst fn FreeInstanceBuffers();
            inst fn GetAllocInfo(contextIndex: i32) -> crate::UnityEngine::Rendering::IndirectBufferAllocInfo;
            inst fn GetAllocInfoSubArray(contextIndex: i32) -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectBufferAllocInfo>;
            inst fn GetBufferContext(contextIndex: i32) -> crate::UnityEngine::Rendering::IndirectBufferContext;
            inst fn GetLimits(contextIndex: i32) -> crate::UnityEngine::Rendering::IndirectBufferLimits;
            inst fn GrowBuffers();
            inst fn ImportBuffers(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>) -> crate::UnityEngine::Rendering::IndirectBufferContextHandles;
            inst fn Init();
            inst fn ResetAllocators();
            inst fn SetBufferContext(contextIndex: i32, ctx: crate::UnityEngine::Rendering::IndirectBufferContext);
            inst fn SyncContexts();
            inst fn TryAllocateContext(viewID: i32) -> i32;
            inst fn TryGetContextIndex(viewID: i32) -> i32;
            inst fn get_allocationCounters() -> crate::Unity::Collections::NativeArray_1<i32>;
            inst fn get_dispatchArgsBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_drawArgsBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_drawInfoBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_drawInfoGlobalArray() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectDrawInfo>;
            inst fn get_indirectDrawArgsBufferHandle() -> crate::UnityEngine::GraphicsBufferHandle;
            inst fn get_instanceBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_instanceInfoBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_instanceInfoGlobalArray() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectInstanceInfo>;
            inst fn get_visibleInstanceBufferHandle() -> crate::UnityEngine::GraphicsBufferHandle;
        }
    }
}
