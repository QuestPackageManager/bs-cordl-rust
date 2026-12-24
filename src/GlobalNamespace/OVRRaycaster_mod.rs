use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRRaycaster")]
cordl_type! {
    #[il2cpp("", "OVRRaycaster", feature = "OVRRaycaster")]
    class OVRRaycaster: crate::UnityEngine::UI::GraphicRaycaster, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
        }
        fields {
            pub pointer: __il::Gc<crate::UnityEngine::GameObject>,
            pub sortOrder: i32,
            pub m_Canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub m_RayTransformer: __il::Gc<crate::GlobalNamespace::OVRRayTransformer>,
            pub m_RaycastResults: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRRaycaster_RaycastHit>>,
        }
        types {
            #[cfg(feature = "OVRRaycaster+RaycastHit")]
            pub RaycastHit = crate::GlobalNamespace::OVRRaycaster_RaycastHit;
        }
        methods {
            inst fn GetScreenPosition(raycastResult: crate::UnityEngine::EventSystems::RaycastResult) -> crate::UnityEngine::Vector2;
            inst fn GraphicRaycast(canvas: __il::Gc<crate::UnityEngine::Canvas>, rayTransformer: __il::Gc<crate::GlobalNamespace::OVRRayTransformer>, ray: crate::UnityEngine::Ray, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRRaycaster_RaycastHit>>, checkOnlyRaycastableGraphics: bool);
            virtual(23) fn IsFocussed() -> bool;
            ctor fn New();
            virtual(24) fn OnPointerEnter(e: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            static fn RayIntersectsRectTransform(rectTransform: __il::Gc<crate::UnityEngine::RectTransform>, ray: crate::UnityEngine::Ray, worldPos: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn RaycastOnRaycastableGraphics(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            inst fn RaycastPointer(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            virtual(17) fn Raycast_PointerEventData_List_1_1(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>) = "Raycast";
            inst fn Raycast_Ray__cordl_bool__cordl_bool0(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>, ray: crate::UnityEngine::Ray, checkForBlocking: bool, checkOnlyRaycastable: bool) = "Raycast";
            virtual(6) fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_canvas() -> __il::Gc<crate::UnityEngine::Canvas>;
            virtual(18) fn get_eventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_rayTransformer() -> __il::Gc<crate::GlobalNamespace::OVRRayTransformer>;
            virtual(20) fn get_sortOrderPriority() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRRaycaster+RaycastHit")]
cordl_type! {
    #[il2cpp("", "OVRRaycaster/RaycastHit", feature = "OVRRaycaster+RaycastHit")]
    struct OVRRaycaster_RaycastHit {
        fields {
            pub graphic: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub worldPos: crate::UnityEngine::Vector3,
            pub fromMouse: bool,
        }
    }
}
