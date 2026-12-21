use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+RenderPipelines+Core+Runtime+Shared+CameraCaptureBridge")]
cordl_type! {
    #[il2cpp("Unity.RenderPipelines.Core.Runtime.Shared", "CameraCaptureBridge", feature = "Unity+RenderPipelines+Core+Runtime+Shared+CameraCaptureBridge")]
    class CameraCaptureBridge: __il::Il2CppObject {
        methods {
            static fn GetCachedCaptureActionsEnumerator(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>>;
        }
    }
}
