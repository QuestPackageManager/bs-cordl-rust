use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CommandBufferGOCore")]
cordl_type! {
    #[il2cpp("", "CommandBufferGOCore", feature = "CommandBufferGOCore")]
    class CommandBufferGOCore: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _cameras: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Camera>, __il::Gc<crate::GlobalNamespace::CommandBufferOwners>>>,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
        }
        methods {
            virtual(7) fn CamerasDict() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Camera>, __il::Gc<crate::GlobalNamespace::CommandBufferOwners>>>;
            virtual(5) fn CommandBufferCameraEvent() -> crate::UnityEngine::Rendering::CameraEvent;
            virtual(6) fn CreateCommandBuffer(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            virtual(4) fn OnWillRenderObject();
            inst fn _ctor() = ".ctor";
        }
    }
}
