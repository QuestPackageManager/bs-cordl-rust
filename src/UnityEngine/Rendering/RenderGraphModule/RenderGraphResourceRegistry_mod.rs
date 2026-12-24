use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphResourceRegistry", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry")]
    class RenderGraphResourceRegistry: __il::Il2CppObject {
        fields {
            pub m_RenderGraphResources: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry_RenderGraphResourcesData>>>,
            pub m_RendererListResources: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::RendererListResource>>,
            pub m_RendererListLegacyResources: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::RendererListLegacyResource>>,
            pub m_RenderGraphDebug: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugParams>,
            pub m_ResourceLogger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>,
            pub m_FrameInformationLogger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>,
            pub m_CurrentFrameIndex: i32,
            pub m_ExecutionCount: i32,
            pub m_CurrentBackbuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_ActiveRendererLists: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RendererList>>,
            pub forceManualClearOfResource: bool,
        }
        consts {
            kInitialRendererListCount: i32 = 256i32;
            kSharedResourceLifetime: i32 = 30i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry+RenderGraphResourcesData")]
            pub RenderGraphResourcesData = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry_RenderGraphResourcesData;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry+ResourceCallback")]
            pub ResourceCallback = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry_ResourceCallback;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry+ResourceCreateCallback")]
            pub ResourceCreateCallback = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry_ResourceCreateCallback;
        }
        methods {
            inst fn BeginExecute(currentFrameIndex: i32);
            inst fn BeginRenderGraph(executionCount: i32);
            inst fn CheckBufferResource(bufferResource: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BufferResource>);
            inst fn CheckHandleValidity_ByRef0(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) = "CheckHandleValidity";
            inst fn CheckHandleValidity_RenderGraphResourceType_i32_1(_cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType, index: i32) = "CheckHandleValidity";
            inst fn CheckTextureResource(texResource: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::TextureResource>);
            inst fn Cleanup();
            inst fn Clear(onException: bool);
            inst fn ClearResource(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, _cordl_type: i32, index: i32) -> bool;
            inst fn ClearTexture(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, resource: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::TextureResource>);
            inst fn CreateBuffer(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc>, transientPassIndex: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle;
            inst fn CreateGizmoRendererList(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>, gizmoSubset: __il::ByRef<crate::UnityEngine::Rendering::GizmoSubset>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn CreatePooledResource_ByRef1(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> bool = "CreatePooledResource";
            inst fn CreatePooledResource_i32_i32_0(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, _cordl_type: i32, index: i32) -> bool = "CreatePooledResource";
            inst fn CreateRendererList_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RendererUtils::RendererListDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateRendererList";
            inst fn CreateRendererList_ByRef1(desc: __il::ByRef<crate::UnityEngine::Rendering::RendererListParams>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateRendererList";
            inst fn CreateRendererLists(rendererLists: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, manualDispatch: bool);
            inst fn CreateShadowRendererList(context: crate::UnityEngine::Rendering::ScriptableRenderContext, shadowDrawinSettings: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowDrawingSettings>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn CreateSharedTexture(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, explicitRelease: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn CreateSkyboxRendererList_Matrix4x4_Matrix4x4_1(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>, projectionMatrix: crate::UnityEngine::Matrix4x4, viewMatrix: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateSkyboxRendererList";
            inst fn CreateSkyboxRendererList_Matrix4x4_Matrix4x4_Matrix4x4_Matrix4x4_2(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>, projectionMatrixL: crate::UnityEngine::Matrix4x4, viewMatrixL: crate::UnityEngine::Matrix4x4, projectionMatrixR: crate::UnityEngine::Matrix4x4, viewMatrixR: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateSkyboxRendererList";
            inst fn CreateSkyboxRendererList_ScriptableRenderContext_ByRef0(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateSkyboxRendererList";
            inst fn CreateTexture(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, transientPassIndex: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn CreateTextureCallback(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, res: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>) -> bool;
            inst fn CreateUIOverlayRendererList(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>, uiSubset: __il::ByRef<crate::UnityEngine::Rendering::UISubset>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn CreateWireOverlayRendererList(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn EnableIntraFrameMemoryAliasing(enabled: bool);
            inst fn EndExecute();
            inst fn FlushLogs();
            inst fn GetBufferResourceCount() -> i32;
            inst fn GetBufferResourceDesc(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, noThrowOnInvalidDesc: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc as __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc>;
            inst fn GetBufferResource_ByRef0(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BufferResource> = "GetBufferResource";
            inst fn GetBufferResource_i32_1(index: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BufferResource> = "GetBufferResource";
            inst fn GetBuffer_ByRef0(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>) -> __il::Gc<crate::UnityEngine::GraphicsBuffer> = "GetBuffer";
            inst fn GetBuffer_i32_1(index: i32) -> __il::Gc<crate::UnityEngine::GraphicsBuffer> = "GetBuffer";
            inst fn GetFormat(color: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, depthStencil: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn GetLatestVersionHandle(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle;
            inst fn GetRayTracingAccelerationStructure(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureHandle>) -> __il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>;
            inst fn GetRayTracingAccelerationStructureResource(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureResource>;
            inst fn GetRayTracingAccelerationStructureResourceCount() -> i32;
            inst fn GetRenderGraphResourceName_ByRef0(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> __il::Gc<__il::Il2CppString> = "GetRenderGraphResourceName";
            inst fn GetRenderGraphResourceName_RenderGraphResourceType_i32_1(_cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType, index: i32) -> __il::Gc<__il::Il2CppString> = "GetRenderGraphResourceName";
            inst fn GetRenderGraphResourceTransientIndex(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> i32;
            inst fn GetRenderTargetInfo(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, outInfo: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo>);
            inst fn GetRendererList(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>) -> crate::UnityEngine::Rendering::RendererList;
            inst fn GetResourceCount(_cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType) -> i32;
            inst fn GetResourceLowLevel(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>;
            inst fn GetSharedResourceCount(_cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType) -> i32;
            inst fn GetTextureResourceCount() -> i32;
            inst fn GetTextureResourceDesc(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, noThrowOnInvalidDesc: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc as __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>;
            inst fn GetTextureResource_ByRef0(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::TextureResource> = "GetTextureResource";
            inst fn GetTextureResource_i32_1(index: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::TextureResource> = "GetTextureResource";
            inst fn GetTexture_ByRef0(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> = "GetTexture";
            inst fn GetTexture_i32_1(index: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> = "GetTexture";
            inst fn GetZeroVersionHandle(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle;
            inst fn ImportBackbuffer(rt: crate::UnityEngine::Rendering::RenderTargetIdentifier, info: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo>, importParams: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ImportResourceParams>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn ImportBuffer(graphicsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle;
            inst fn ImportRayTracingAccelerationStructure(accelStruct: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>>, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureHandle;
            inst fn ImportTexture_ByRef__cordl_bool1(rt: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, importParams: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ImportResourceParams>, isBuiltin: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ImportTexture";
            inst fn ImportTexture_RenderTargetInfo_ByRef2(rt: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, info: crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo, importParams: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ImportResourceParams>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ImportTexture";
            inst fn ImportTexture__cordl_bool0(rt: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, isBuiltin: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ImportTexture";
            inst fn IncrementReadCount(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>);
            inst fn IncrementWriteCount(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle;
            inst fn IsGraphicsResourceCreated(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> bool;
            inst fn IsRenderGraphResourceImported_ByRef0(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> bool = "IsRenderGraphResourceImported";
            inst fn IsRenderGraphResourceImported_RenderGraphResourceType_i32_1(_cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType, index: i32) -> bool = "IsRenderGraphResourceImported";
            inst fn IsRenderGraphResourceShared_ByRef1(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> bool = "IsRenderGraphResourceShared";
            inst fn IsRenderGraphResourceShared_RenderGraphResourceType_i32_0(_cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType, index: i32) -> bool = "IsRenderGraphResourceShared";
            inst fn IsRendererListCreated(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>) -> bool;
            inst fn LogResources();
            inst fn ManageSharedRenderGraphResources();
            ctor fn New_0();
            ctor fn New_RenderGraphDebugParams_RenderGraphLogger1(renderGraphDebug: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugParams>, frameInformationLogger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            inst fn PurgeUnusedGraphicsResources();
            inst fn RefreshSharedTextureDesc(texture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>);
            inst fn ReleasePooledResource_ByRef1(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) = "ReleasePooledResource";
            inst fn ReleasePooledResource_i32_i32_0(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, _cordl_type: i32, index: i32) = "ReleasePooledResource";
            inst fn ReleaseSharedTexture(texture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn ReleaseTextureCallback(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, res: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>);
            inst fn SetTextureAsMemoryLess(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>);
            inst fn TextureNeedsFallback(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> bool;
            inst fn UpdateSharedResourceLastFrameIndex_ByRef1(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) = "UpdateSharedResourceLastFrameIndex";
            inst fn UpdateSharedResourceLastFrameIndex_i32_i32_0(_cordl_type: i32, index: i32) = "UpdateSharedResourceLastFrameIndex";
            inst fn ValidateBufferDesc(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc>);
            inst fn ValidateFormat(color: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, depthStencil: crate::UnityEngine::Experimental::Rendering::GraphicsFormat);
            inst fn ValidateRenderTarget(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>);
            inst fn ValidateRendererListDesc(desc: __il::ByRef<crate::UnityEngine::Rendering::RendererUtils::RendererListDesc>);
            inst fn ValidateTextureDesc(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_RenderGraphDebugParams_RenderGraphLogger1(renderGraphDebug: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugParams>, frameInformationLogger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>) = ".ctor";
            static fn get_current() -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry+RenderGraphResourcesData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphResourceRegistry/RenderGraphResourcesData", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry+RenderGraphResourcesData")]
    class RenderGraphResourceRegistry_RenderGraphResourcesData: __il::Il2CppObject {
        fields {
            pub resourceArray: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>>>,
            pub sharedResourcesCount: i32,
            pub pool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResourcePool>,
            pub createResourceCallback: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry_ResourceCreateCallback>,
            pub releaseResourceCallback: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry_ResourceCallback>,
        }
        methods {
            inst fn AddNewRenderGraphResource<ResType>(outRes: __il::ByRefMut<ResType>, pooledResource: bool) -> i32;
            inst fn Cleanup();
            inst fn Clear(onException: bool, frameIndex: i32);
            ctor fn New();
            inst fn PurgeUnusedGraphicsResources(frameIndex: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry+ResourceCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphResourceRegistry/ResourceCallback", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry+ResourceCallback")]
    class RenderGraphResourceRegistry_ResourceCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, res: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, res: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry+ResourceCreateCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphResourceRegistry/ResourceCreateCallback", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourceRegistry+ResourceCreateCallback")]
    class RenderGraphResourceRegistry_ResourceCreateCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, res: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, res: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
