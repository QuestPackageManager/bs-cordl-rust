use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ScriptableRenderContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ScriptableRenderContext", feature = "UnityEngine+Rendering+ScriptableRenderContext")]
    struct ScriptableRenderContext {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::ScriptableRenderContext>,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ScriptableRenderContext+CullShadowCastersContext")]
            pub CullShadowCastersContext = crate::UnityEngine::Rendering::ScriptableRenderContext_CullShadowCastersContext;
        }
        methods {
            inst fn BeginRenderPass(width: i32, height: i32, samples: i32, attachments: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::AttachmentDescriptor>, depthAttachmentIndex: i32);
            static fn BeginRenderPass_Internal(_cordl_self: crate::System::IntPtr, width: i32, height: i32, volumeDepth: i32, samples: i32, colors: crate::System::IntPtr, colorCount: i32, depthAttachmentIndex: i32);
            static fn BeginSubPass_Internal(_cordl_self: crate::System::IntPtr, colors: crate::System::IntPtr, colorCount: i32, inputs: crate::System::IntPtr, inputCount: i32, isDepthReadOnly: bool, isStencilReadOnly: bool);
            inst fn BeginSubPass_NativeArray_1__cordl_bool0(colors: crate::Unity::Collections::NativeArray_1<i32>, inputs: crate::Unity::Collections::NativeArray_1<i32>, isDepthStencilReadOnly: bool) = "BeginSubPass";
            inst fn BeginSubPass__cordl_bool1(colors: crate::Unity::Collections::NativeArray_1<i32>, isDepthStencilReadOnly: bool) = "BeginSubPass";
            inst fn CreateGizmoRendererList(camera: __il::Gc<crate::UnityEngine::Camera>, gizmoSubset: crate::UnityEngine::Rendering::GizmoSubset) -> crate::UnityEngine::Rendering::RendererList;
            inst fn CreateGizmoRendererList_Internal(camera: __il::Gc<crate::UnityEngine::Camera>, gizmoSubset: crate::UnityEngine::Rendering::GizmoSubset) -> crate::UnityEngine::Rendering::RendererList;
            static fn CreateGizmoRendererList_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, camera: crate::System::IntPtr, gizmoSubset: crate::UnityEngine::Rendering::GizmoSubset, ret: __il::ByRefMut<crate::UnityEngine::Rendering::RendererList>);
            inst fn CreateRendererList(param: __il::ByRefMut<crate::UnityEngine::Rendering::RendererListParams>) -> crate::UnityEngine::Rendering::RendererList;
            inst fn CreateRendererList_Internal(cullResults: crate::System::IntPtr, drawingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::DrawingSettings>, filteringSettings: __il::ByRefMut<crate::UnityEngine::Rendering::FilteringSettings>, tagName: crate::UnityEngine::Rendering::ShaderTagId, isPassTagName: bool, tagValues: crate::System::IntPtr, stateBlocks: crate::System::IntPtr, stateCount: i32) -> crate::UnityEngine::Rendering::RendererList;
            static fn CreateRendererList_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, cullResults: crate::System::IntPtr, drawingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::DrawingSettings>, filteringSettings: __il::ByRefMut<crate::UnityEngine::Rendering::FilteringSettings>, tagName: __il::ByRef<crate::UnityEngine::Rendering::ShaderTagId>, isPassTagName: bool, tagValues: crate::System::IntPtr, stateBlocks: crate::System::IntPtr, stateCount: i32, ret: __il::ByRefMut<crate::UnityEngine::Rendering::RendererList>);
            inst fn CreateShadowRendererList(settings: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowDrawingSettings>) -> crate::UnityEngine::Rendering::RendererList;
            inst fn CreateShadowRendererList_Internal(shadowDrawinSettings: crate::System::IntPtr) -> crate::UnityEngine::Rendering::RendererList;
            static fn CreateShadowRendererList_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, shadowDrawinSettings: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Rendering::RendererList>);
            inst fn CreateSkyboxRendererList_Camera2(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::Rendering::RendererList = "CreateSkyboxRendererList";
            inst fn CreateSkyboxRendererList_Internal(camera: __il::Gc<crate::UnityEngine::Camera>, mode: i32, proj: crate::UnityEngine::Matrix4x4, view: crate::UnityEngine::Matrix4x4, projR: crate::UnityEngine::Matrix4x4, viewR: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Rendering::RendererList;
            static fn CreateSkyboxRendererList_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, camera: crate::System::IntPtr, mode: i32, proj: __il::ByRef<crate::UnityEngine::Matrix4x4>, view: __il::ByRef<crate::UnityEngine::Matrix4x4>, projR: __il::ByRef<crate::UnityEngine::Matrix4x4>, viewR: __il::ByRef<crate::UnityEngine::Matrix4x4>, ret: __il::ByRefMut<crate::UnityEngine::Rendering::RendererList>);
            inst fn CreateSkyboxRendererList_Matrix4x4_Matrix4x4_1(camera: __il::Gc<crate::UnityEngine::Camera>, projectionMatrix: crate::UnityEngine::Matrix4x4, viewMatrix: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Rendering::RendererList = "CreateSkyboxRendererList";
            inst fn CreateSkyboxRendererList_Matrix4x4_Matrix4x4_Matrix4x4_Matrix4x4_0(camera: __il::Gc<crate::UnityEngine::Camera>, projectionMatrixL: crate::UnityEngine::Matrix4x4, viewMatrixL: crate::UnityEngine::Matrix4x4, projectionMatrixR: crate::UnityEngine::Matrix4x4, viewMatrixR: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Rendering::RendererList = "CreateSkyboxRendererList";
            inst fn CreateUIOverlayRendererList_Camera0(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::Rendering::RendererList = "CreateUIOverlayRendererList";
            inst fn CreateUIOverlayRendererList_Internal(camera: __il::Gc<crate::UnityEngine::Camera>, uiSubset: crate::UnityEngine::Rendering::UISubset) -> crate::UnityEngine::Rendering::RendererList;
            static fn CreateUIOverlayRendererList_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, camera: crate::System::IntPtr, uiSubset: crate::UnityEngine::Rendering::UISubset, ret: __il::ByRefMut<crate::UnityEngine::Rendering::RendererList>);
            inst fn CreateUIOverlayRendererList_UISubset1(camera: __il::Gc<crate::UnityEngine::Camera>, uiSubset: crate::UnityEngine::Rendering::UISubset) -> crate::UnityEngine::Rendering::RendererList = "CreateUIOverlayRendererList";
            inst fn CreateWireOverlayRendererList(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::Rendering::RendererList;
            inst fn CreateWireOverlayRendererList_Internal(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::Rendering::RendererList;
            static fn CreateWireOverlayRendererList_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, camera: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Rendering::RendererList>);
            inst fn Cull(parameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>) -> crate::UnityEngine::Rendering::CullingResults;
            inst fn CullShadowCasters(cullingResults: crate::UnityEngine::Rendering::CullingResults, infos: crate::UnityEngine::Rendering::ShadowCastersCullingInfos);
            inst fn DrawWireOverlay(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn DrawWireOverlay_Impl(camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn DrawWireOverlay_Impl_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, camera: crate::System::IntPtr);
            static fn EmitGeometryForCamera(camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn EmitGeometryForCamera_Injected(camera: crate::System::IntPtr);
            inst fn EndRenderPass();
            static fn EndRenderPass_Internal(_cordl_self: crate::System::IntPtr);
            inst fn EndSubPass();
            static fn EndSubPass_Internal(_cordl_self: crate::System::IntPtr);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ScriptableRenderContext0(other: crate::UnityEngine::Rendering::ScriptableRenderContext) -> bool = "Equals";
            inst fn ExecuteCommandBuffer(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn ExecuteCommandBufferAsync(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, queueType: crate::UnityEngine::Rendering::ComputeQueueType);
            inst fn ExecuteCommandBufferAsync_Internal(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, queueType: crate::UnityEngine::Rendering::ComputeQueueType);
            static fn ExecuteCommandBufferAsync_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, commandBuffer: crate::System::IntPtr, queueType: crate::UnityEngine::Rendering::ComputeQueueType);
            inst fn ExecuteCommandBuffer_Internal(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            static fn ExecuteCommandBuffer_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, commandBuffer: crate::System::IntPtr);
            inst fn GetCameras(results: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            inst fn GetCameras_Internal(listType: __il::Gc<crate::System::Type>, resultList: __il::Gc<__il::Il2CppObject>);
            virtual(2) fn GetHashCode() -> i32;
            inst fn HasInvokeOnRenderObjectCallbacks() -> bool;
            static fn HasInvokeOnRenderObjectCallbacks_Internal() -> bool;
            static fn InitializeSortSettings(camera: __il::Gc<crate::UnityEngine::Camera>, sortingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::SortingSettings>);
            static fn InitializeSortSettings_Injected(camera: crate::System::IntPtr, sortingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::SortingSettings>);
            static fn Internal_Cull(parameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>, renderLoop: crate::UnityEngine::Rendering::ScriptableRenderContext, results: crate::System::IntPtr);
            static fn Internal_CullShadowCasters(renderLoop: crate::UnityEngine::Rendering::ScriptableRenderContext, context: crate::System::IntPtr);
            static fn Internal_CullShadowCasters_Injected(renderLoop: __il::ByRef<crate::UnityEngine::Rendering::ScriptableRenderContext>, context: crate::System::IntPtr);
            static fn Internal_Cull_Injected(parameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>, renderLoop: __il::ByRef<crate::UnityEngine::Rendering::ScriptableRenderContext>, results: crate::System::IntPtr);
            inst fn Internal_GetPtr() -> crate::System::IntPtr;
            inst fn PrepareRendererListsAsync(rendererLists: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RendererList>>);
            inst fn PrepareRendererListsAsync_Internal(rendererLists: __il::Gc<__il::Il2CppObject>);
            inst fn QueryRendererListStatus(rendererList: crate::UnityEngine::Rendering::RendererList) -> crate::UnityEngine::Rendering::RendererListStatus;
            inst fn QueryRendererListStatus_Internal(handle: crate::UnityEngine::Rendering::RendererList) -> crate::UnityEngine::Rendering::RendererListStatus;
            static fn QueryRendererListStatus_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, handle: __il::ByRef<crate::UnityEngine::Rendering::RendererList>) -> crate::UnityEngine::Rendering::RendererListStatus;
            inst fn SetupCameraProperties_Camera__cordl_bool0(camera: __il::Gc<crate::UnityEngine::Camera>, stereoSetup: bool) = "SetupCameraProperties";
            inst fn SetupCameraProperties_Internal(camera: __il::Gc<crate::UnityEngine::Camera>, stereoSetup: bool, eye: i32);
            static fn SetupCameraProperties_Internal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, camera: crate::System::IntPtr, stereoSetup: bool, eye: i32);
            inst fn SetupCameraProperties_i32_1(camera: __il::Gc<crate::UnityEngine::Camera>, stereoSetup: bool, eye: i32) = "SetupCameraProperties";
            inst fn Submit();
            inst fn SubmitForRenderPassValidation() -> bool;
            inst fn SubmitForRenderPassValidation_Internal() -> bool;
            inst fn Submit_Internal();
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ScriptableRenderContext+CullShadowCastersContext"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ScriptableRenderContext/CullShadowCastersContext", feature = "UnityEngine+Rendering+ScriptableRenderContext+CullShadowCastersContext")]
    struct ScriptableRenderContext_CullShadowCastersContext {
        fields {
            pub cullResults: crate::System::IntPtr,
            pub splitBuffer: __il::Gc<__il::Il2CppObject>,
            pub splitBufferLength: i32,
            pub perLightInfos: __il::Gc<__il::Il2CppObject>,
            pub perLightInfoCount: i32,
        }
    }
}
