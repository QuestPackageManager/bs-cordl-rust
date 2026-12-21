use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+OVRPointerEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "OVRPointerEventData", feature = "UnityEngine+EventSystems+OVRPointerEventData")]
    class OVRPointerEventData: crate::UnityEngine::EventSystems::PointerEventData {
        fields {
            pub worldSpaceRay: crate::UnityEngine::Ray,
            pub swipeStart: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>) = ".ctor";
        }
    }
}
