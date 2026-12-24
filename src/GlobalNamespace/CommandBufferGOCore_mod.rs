use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CommandBufferGOCore")]
cordl_type! {
    #[il2cpp("", "CommandBufferGOCore", feature = "CommandBufferGOCore")]
    class CommandBufferGOCore: crate::UnityEngine::MonoBehaviour, contract = CommandBufferGOCore_Methods, marker = UnityObject {
        fields {
            pub _cameras: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Camera>, __il::Gc<crate::GlobalNamespace::CommandBufferOwners>>>,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
        }
        methods {
            abstract(7) fn CamerasDict() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Camera>, __il::Gc<crate::GlobalNamespace::CommandBufferOwners>>>;
            abstract(5) fn CommandBufferCameraEvent() -> crate::UnityEngine::Rendering::CameraEvent;
            abstract(6) fn CreateCommandBuffer(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            virtual(4) fn OnWillRenderObject();
            inst fn _ctor() = ".ctor";
        }
    }
}
