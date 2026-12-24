use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CommandBufferBlurryScreenGrab")]
cordl_type! {
    #[il2cpp("", "CommandBufferBlurryScreenGrab", feature = "CommandBufferBlurryScreenGrab")]
    class CommandBufferBlurryScreenGrab: crate::GlobalNamespace::CommandBufferGOCore, marker = UnityObject {
        fields {
            pub _kawaseBlurRenderer: __il::Gc<crate::GlobalNamespace::KawaseBlurRendererSO>,
            pub _kernelSize: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize,
            pub _cameraEvent: crate::UnityEngine::Rendering::CameraEvent,
            pub _downsample: i32,
        }
        methods {
            virtual(7) fn CamerasDict() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Camera>, __il::Gc<crate::GlobalNamespace::CommandBufferOwners>>>;
            virtual(5) fn CommandBufferCameraEvent() -> crate::UnityEngine::Rendering::CameraEvent;
            virtual(6) fn CreateCommandBuffer(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
