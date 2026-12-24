use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+OVRPhysicsRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "OVRPhysicsRaycaster", feature = "UnityEngine+EventSystems+OVRPhysicsRaycaster")]
    class OVRPhysicsRaycaster: crate::UnityEngine::EventSystems::BaseRaycaster, marker = UnityObject {
        fields {
            pub m_EventMask: crate::UnityEngine::LayerMask,
            pub sortOrder: i32,
        }
        consts {
            kNoEventMaskSet: i32 = -1i32;
        }
        methods {
            inst fn GetScreenPos(worldPosition: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector2;
            ctor fn New();
            virtual(17) fn Raycast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            inst fn Spherecast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>, radius: f32);
            inst fn _ctor() = ".ctor";
            virtual(22) fn get_depth() -> i32;
            virtual(18) fn get_eventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_eventMask() -> crate::UnityEngine::LayerMask;
            inst fn get_finalEventMask() -> i32;
            virtual(20) fn get_sortOrderPriority() -> i32;
            inst fn set_eventMask(value: crate::UnityEngine::LayerMask);
        }
    }
}
