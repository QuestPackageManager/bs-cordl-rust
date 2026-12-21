use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+UIRenderDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "UIRenderDevice", feature = "UnityEngine+UIElements+UIR+UIRenderDevice")]
    class UIRenderDevice: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_DefaultStencilState: crate::System::IntPtr,
            pub m_VertexDecl: crate::System::IntPtr,
            pub m_FirstPage: __il::Gc<crate::UnityEngine::UIElements::UIR::Page>,
            pub m_NextPageVertexCount: u32,
            pub m_LargeMeshVertexCount: u32,
            pub m_IndexToVertexCountRatio: f32,
            pub m_DeferredFrees: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::UIRenderDevice_AllocToFree>>>>,
            pub m_Updates: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::UIRenderDevice_AllocToUpdate>>>>,
            pub m_MeshesPendingFree: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>>>,
            pub m_CommandListManager: __il::Gc<crate::UnityEngine::UIElements::UIR::CommandListManager>,
            pub m_Fences: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_ConstantProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub m_BatchProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub m_FrameIndex: u32,
            pub m_NextUpdateID: u32,
            pub m_DrawStats: crate::UnityEngine::UIElements::UIR::UIRenderDevice_DrawStatistics,
            pub m_RenderingInProgress: bool,
            pub m_MeshHandles: __il::Gc<crate::UnityEngine::UIElements::UIR::LinkedPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>>>,
            pub m_DrawParams: __il::Gc<crate::UnityEngine::UIElements::UIR::DrawParams>,
            pub m_TextureSlotManager: __il::Gc<crate::UnityEngine::UIElements::UIR::TextureSlotManager>,
            pub m_ScreenSpaceAlteredMaterials: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::Material>>>,
            pub _breakBatches_k__BackingField: bool,
            pub _isFlat_k__BackingField: bool,
            pub _forceGammaRendering_k__BackingField: bool,
            pub _disposed_k__BackingField: bool,
        }
        consts {
            k_MaxQueuedFrameCount: u32 = 4u32;
            k_PruneEmptyPageFrameCount: i32 = 60i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+UIRenderDevice+AllocToFree")]
            pub AllocToFree = crate::UnityEngine::UIElements::UIR::UIRenderDevice_AllocToFree;
            #[cfg(feature = "UnityEngine+UIElements+UIR+UIRenderDevice+AllocToUpdate")]
            pub AllocToUpdate = crate::UnityEngine::UIElements::UIR::UIRenderDevice_AllocToUpdate;
            #[cfg(feature = "UnityEngine+UIElements+UIR+UIRenderDevice+DeviceToFree")]
            pub DeviceToFree = crate::UnityEngine::UIElements::UIR::UIRenderDevice_DeviceToFree;
            #[cfg(feature = "UnityEngine+UIElements+UIR+UIRenderDevice+DrawStatistics")]
            pub DrawStatistics = crate::UnityEngine::UIElements::UIR::UIRenderDevice_DrawStatistics;
            #[cfg(feature = "UnityEngine+UIElements+UIR+UIRenderDevice+EvaluationFlags")]
            pub EvaluationFlags = crate::UnityEngine::UIElements::UIR::UIRenderDevice_EvaluationFlags;
            #[cfg(feature = "UnityEngine+UIElements+UIR+UIRenderDevice+EvaluationState")]
            pub EvaluationState = crate::UnityEngine::UIElements::UIR::UIRenderDevice_EvaluationState;
        }
        methods {
            inst fn ActiveUpdatesForMeshHandle(mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::UIRenderDevice_AllocToUpdate>>;
            inst fn AdvanceFrame();
            inst fn Allocate_MeshHandle_u32__cordl_bool1(meshHandle: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>, vertexCount: u32, indexCount: u32, vertexData: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>, indexData: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<u16>>, shortLived: bool) = "Allocate";
            inst fn Allocate_u32_ByRefMut0(vertexCount: u32, indexCount: u32, vertexData: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>, indexData: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<u16>>, indexOffset: __il::ByRefMut<u16>) -> __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle> = "Allocate";
            inst fn ApplyBatchState(st: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::UIRenderDevice_EvaluationState>);
            inst fn ApplyDrawCommandState(cmd: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, textureSlot: i32, newMat: __il::Gc<crate::UnityEngine::Material>, newMatDiffers: bool, userProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, defaultTextureSlotCountFlags: crate::UnityEngine::UIElements::UIR::UIRenderDevice_EvaluationFlags, kickRanges: bool, gradientSettings: __il::Gc<crate::UnityEngine::Texture>, shaderInfo: __il::Gc<crate::UnityEngine::Texture>, st: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::UIRenderDevice_EvaluationState>);
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DrawRanges(ib: __il::Gc<crate::UnityEngine::UIElements::UIR::Utility_GPUBuffer_1<u16>>, vb: __il::Gc<crate::UnityEngine::UIElements::UIR::Utility_GPUBuffer_1<crate::UnityEngine::UIElements::Vertex>>, ranges: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::UIR::DrawBufferRange>, commandList: __il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>);
            inst fn EvaluateChain(head: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, defaultMat: __il::Gc<crate::UnityEngine::Material>, gradientSettings: __il::Gc<crate::UnityEngine::Texture>, shaderInfo: __il::Gc<crate::UnityEngine::Texture>, scissor: crate::System::Nullable_1<crate::UnityEngine::Rect>, boundsMin: crate::UnityEngine::Vector2, pixelsPerPoint: f32, isSerializing: bool, defaultTextureSlotCount: crate::UnityEngine::UIElements::TextureSlotCount, isRenderingNestedTreeRT: bool, immediateException: __il::ByRefMut<__il::Gc<crate::System::Exception>>);
            static fn FlagsToTextureSlotCount(flags: crate::UnityEngine::UIElements::UIR::UIRenderDevice_EvaluationFlags) -> i32;
            static fn FlushAllPendingDeviceDisposes();
            inst fn Free(mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>);
            inst fn GatherDrawStatistics() -> crate::UnityEngine::UIElements::UIR::UIRenderDevice_DrawStatistics;
            inst fn InitVertexDeclaration();
            inst fn InitializeConstantProperties(constantProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, gradientSettings: __il::Gc<crate::UnityEngine::Texture>, shaderInfo: __il::Gc<crate::UnityEngine::Texture>);
            inst fn KickRanges(ranges: __il::Gc<__il::Il2CppObject>, rangesReady: __il::ByRefMut<i32>, rangesStart: __il::ByRefMut<i32>, rangesCount: i32, curPage: __il::Gc<crate::UnityEngine::UIElements::UIR::Page>, commandList: __il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>);
            ctor fn New(initialVertexCapacity: u32, initialIndexCapacity: u32, isFlat: bool, forceGammaRendering: bool);
            static fn OnEngineUpdateGlobal();
            static fn OnFlushPendingResources();
            inst fn OnFrameRenderingBegin();
            static fn PrepareForGfxDeviceRecreate();
            static fn ProcessDeviceFreeQueue();
            inst fn PruneUnusedPages();
            static fn PtrToSlice<T>(p: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::Unity::Collections::NativeSlice_1<T>;
            inst fn ResetScreenSpaceMaterials();
            inst fn SetupCommandList(st: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::UIRenderDevice_EvaluationState>, gradientSettings: __il::Gc<crate::UnityEngine::Texture>, shaderInfo: __il::Gc<crate::UnityEngine::Texture>, commandFlags: crate::UnityEngine::UIElements::UIR::CommandFlags);
            static fn TextureSlotCountToFlags(count: crate::UnityEngine::UIElements::TextureSlotCount) -> crate::UnityEngine::UIElements::UIR::UIRenderDevice_EvaluationFlags;
            inst fn TryAllocFromPage(page: __il::Gc<crate::UnityEngine::UIElements::UIR::Page>, vertexCount: u32, indexCount: u32, va: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::Alloc>, ia: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::Alloc>, shortLived: bool) -> bool;
            inst fn UpdateAfterGPUUsedData(mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>, vertexCount: u32, indexCount: u32, vertexData: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>, indexData: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<u16>>, indexOffset: __il::ByRefMut<u16>, allocToUpdate: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::UIRenderDevice_AllocToUpdate>, copyBackIndices: bool);
            inst fn UpdateCopyBackIndices(mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>, copyBackIndices: bool);
            inst fn UpdateFenceValue();
            inst fn Update_ByRefMut0(mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>, vertexCount: u32, vertexData: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>) = "Update";
            inst fn Update_u32_ByRefMut_ByRefMut_ByRefMut1(mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>, vertexCount: u32, indexCount: u32, vertexData: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>, indexData: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<u16>>, indexOffset: __il::ByRefMut<u16>) = "Update";
            inst fn WaitOnCpuFence(fence: u32);
            static fn WrapUpGfxDeviceRecreate();
            inst fn _ctor(initialVertexCapacity: u32, initialIndexCapacity: u32, isFlat: bool, forceGammaRendering: bool) = ".ctor";
            inst fn get_breakBatches() -> bool;
            inst fn get_disposed() -> bool;
            inst fn get_forceGammaRendering() -> bool;
            inst fn get_isFlat() -> bool;
            static fn get_maxVerticesPerPage() -> u32;
            inst fn set_breakBatches(value: bool);
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+UIRenderDevice+AllocToFree")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "UIRenderDevice/AllocToFree", feature = "UnityEngine+UIElements+UIR+UIRenderDevice+AllocToFree")]
    struct UIRenderDevice_AllocToFree {
        fields {
            pub alloc: crate::UnityEngine::UIElements::UIR::Alloc,
            pub page: __il::Gc<crate::UnityEngine::UIElements::UIR::Page>,
            pub vertices: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+UIRenderDevice+AllocToUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "UIRenderDevice/AllocToUpdate", feature = "UnityEngine+UIElements+UIR+UIRenderDevice+AllocToUpdate")]
    struct UIRenderDevice_AllocToUpdate {
        fields {
            pub id: u32,
            pub allocTime: u32,
            pub meshHandle: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>,
            pub permAllocVerts: crate::UnityEngine::UIElements::UIR::Alloc,
            pub permAllocIndices: crate::UnityEngine::UIElements::UIR::Alloc,
            pub permPage: __il::Gc<crate::UnityEngine::UIElements::UIR::Page>,
            pub copyBackIndices: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+UIRenderDevice+DeviceToFree")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "UIRenderDevice/DeviceToFree", feature = "UnityEngine+UIElements+UIR+UIRenderDevice+DeviceToFree")]
    struct UIRenderDevice_DeviceToFree {
        fields {
            pub handle: u32,
            pub page: __il::Gc<crate::UnityEngine::UIElements::UIR::Page>,
            pub commandListManager: __il::Gc<crate::UnityEngine::UIElements::UIR::CommandListManager>,
        }
        methods {
            inst fn Dispose();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+UIRenderDevice+DrawStatistics")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "UIRenderDevice/DrawStatistics", feature = "UnityEngine+UIElements+UIR+UIRenderDevice+DrawStatistics")]
    struct UIRenderDevice_DrawStatistics {
        fields {
            pub currentFrameIndex: i32,
            pub totalIndices: u32,
            pub commandCount: u32,
            pub skippedCommandCount: u32,
            pub drawCommandCount: u32,
            pub disableCommandCount: u32,
            pub materialSetCount: u32,
            pub drawRangeCount: u32,
            pub drawRangeCallCount: u32,
            pub immediateDraws: u32,
            pub stencilRefChanges: u32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+UIRenderDevice+EvaluationFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "UIRenderDevice/EvaluationFlags")]
    enum UIRenderDevice_EvaluationFlags: i32 {
        ForceRenderTypeBitOffset = 3i32,
        ForceRenderTypeBits = 56i32,
        ForceRenderTypeSolid = 8i32,
        ForceRenderTypeSvgGradient = 32i32,
        ForceRenderTypeText = 24i32,
        ForceRenderTypeTextured = 16i32,
        IsRenderingNestedTreeRT = 1024i32,
        IsSerializing = 512i32,
        MustApplyBatchProps = 2i32,
        MustApplyMaterial = 1i32,
        MustApplyStencil = 4i32,
        None = 0i32,
        TextureSlotCount1 = 64i32,
        TextureSlotCount2 = 128i32,
        TextureSlotCount4 = 192i32,
        TextureSlotCount8 = 256i32,
        TextureSlotCountBitOffset = 6i32,
        TextureSlotCountBits = 448i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+UIRenderDevice+EvaluationState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "UIRenderDevice/EvaluationState", feature = "UnityEngine+UIElements+UIR+UIRenderDevice+EvaluationState")]
    struct UIRenderDevice_EvaluationState {
        fields {
            pub activeCommandList: __il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>,
            pub constantProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub batchProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub userProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub stencilRef: i32,
            pub curPage: __il::Gc<crate::UnityEngine::UIElements::UIR::Page>,
            pub flags: crate::UnityEngine::UIElements::UIR::UIRenderDevice_EvaluationFlags,
            pub commandListOwner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
    }
}
