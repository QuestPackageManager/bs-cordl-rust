use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+WorldDocumentRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "WorldDocumentRaycaster", feature = "UnityEngine+UIElements+WorldDocumentRaycaster")]
    class WorldDocumentRaycaster: crate::UnityEngine::EventSystems::BaseRaycaster, marker = UnityObject {
        fields {
            pub m_EventCamera: __il::Gc<crate::UnityEngine::Camera>,
        }
        methods {
            virtual(22) fn GetWorldRay(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, worldRay: __il::ByRefMut<crate::UnityEngine::Ray>, maxDistance: __il::ByRefMut<f32>, layerMask: __il::ByRefMut<i32>) -> bool;
            ctor fn New();
            virtual(17) fn Raycast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            inst fn _ctor() = ".ctor";
            inst fn get_camera() -> __il::Gc<crate::UnityEngine::Camera>;
            virtual(18) fn get_eventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn set_camera(value: __il::Gc<crate::UnityEngine::Camera>);
        }
    }
}
