use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CommandBufferGrabPass")]
cordl_type! {
    #[il2cpp("", "CommandBufferGrabPass", feature = "CommandBufferGrabPass")]
    class CommandBufferGrabPass: crate::GlobalNamespace::CommandBufferGOCore, marker = UnityObject {
        fields {
            pub _textureName: __il::Gc<__il::Il2CppString>,
            pub _cameraEvent: crate::UnityEngine::Rendering::CameraEvent,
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
