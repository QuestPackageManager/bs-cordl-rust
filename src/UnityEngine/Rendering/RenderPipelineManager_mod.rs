use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipelineManager", feature = "UnityEngine+Rendering+RenderPipelineManager")]
    class RenderPipelineManager: __il::Il2CppObject {
        methods {
            static fn BeginCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn BeginContextRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            static fn CleanupRenderPipeline();
            static fn DoRenderLoop_Internal(pipelineAsset: __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>, loopPtr: crate::System::IntPtr, renderRequest: __il::Gc<crate::UnityEngine::Object>);
            static fn EndCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn EndContextRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            static fn GetCurrentPipelineAssetType() -> __il::Gc<__il::Il2CppString>;
            static fn HandleRenderPipelineChange(pipelineAsset: __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>);
            static fn IsPipelineRequireCreation() -> bool;
            static fn OnActiveRenderPipelineAssetChanged(from: __il::Gc<crate::UnityEngine::ScriptableObject>, to: __il::Gc<crate::UnityEngine::ScriptableObject>);
            static fn OnActiveRenderPipelineTypeChanged();
            static fn RecreateCurrentPipeline(pipelineAsset: __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>);
            static fn TryPrepareRenderPipeline(pipelineAsset: __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>) -> bool;
            static fn add_beginCameraRendering(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::ScriptableRenderContext, __il::Gc<crate::UnityEngine::Camera>>>);
            static fn add_beginContextRendering(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::ScriptableRenderContext, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>>>);
            static fn add_endCameraRendering(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::ScriptableRenderContext, __il::Gc<crate::UnityEngine::Camera>>>);
            static fn add_endContextRendering(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::ScriptableRenderContext, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>>>);
            static fn get_currentPipeline() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipeline>;
            static fn get_isCurrentPipelineValid() -> bool;
            static fn remove_beginCameraRendering(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::ScriptableRenderContext, __il::Gc<crate::UnityEngine::Camera>>>);
            static fn remove_beginContextRendering(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::ScriptableRenderContext, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>>>);
            static fn remove_endCameraRendering(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::ScriptableRenderContext, __il::Gc<crate::UnityEngine::Camera>>>);
            static fn remove_endContextRendering(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::ScriptableRenderContext, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>>>);
            static fn set_currentPipeline(value: __il::Gc<crate::UnityEngine::Rendering::RenderPipeline>);
        }
    }
}
