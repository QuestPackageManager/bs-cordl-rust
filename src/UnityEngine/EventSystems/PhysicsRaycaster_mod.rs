use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PhysicsRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PhysicsRaycaster", feature = "UnityEngine+EventSystems+PhysicsRaycaster")]
    class PhysicsRaycaster: crate::UnityEngine::EventSystems::BaseRaycaster, marker = UnityObject {
        fields {
            pub m_EventCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub m_EventMask: crate::UnityEngine::LayerMask,
            pub m_MaxRayIntersections: i32,
            pub m_LastMaxRayIntersections: i32,
            pub m_Hits: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit>>,
        }
        consts {
            kNoEventMaskSet: i32 = -1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+EventSystems+PhysicsRaycaster+RaycastHitComparer")]
            pub RaycastHitComparer = crate::UnityEngine::EventSystems::PhysicsRaycaster_RaycastHitComparer;
        }
        methods {
            inst fn ComputeRayAndDistance(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, ray: __il::ByRefMut<crate::UnityEngine::Ray>, eventDisplayIndex: __il::ByRefMut<i32>, distanceToClipPlane: __il::ByRefMut<f32>) -> bool;
            ctor fn New();
            virtual(17) fn Raycast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            inst fn _ctor() = ".ctor";
            virtual(22) fn get_depth() -> i32;
            virtual(18) fn get_eventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_eventMask() -> crate::UnityEngine::LayerMask;
            inst fn get_finalEventMask() -> i32;
            inst fn get_maxRayIntersections() -> i32;
            inst fn set_eventMask(value: crate::UnityEngine::LayerMask);
            inst fn set_maxRayIntersections(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PhysicsRaycaster+RaycastHitComparer")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PhysicsRaycaster/RaycastHitComparer", feature = "UnityEngine+EventSystems+PhysicsRaycaster+RaycastHitComparer")]
    class PhysicsRaycaster_RaycastHitComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::UnityEngine::RaycastHit>,
        }
        methods {
            inst fn Compare(x: crate::UnityEngine::RaycastHit, y: crate::UnityEngine::RaycastHit) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
