use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+MultipleDisplayUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "MultipleDisplayUtilities", feature = "UnityEngine+UI+MultipleDisplayUtilities")]
    class MultipleDisplayUtilities: __il::Il2CppObject {
        methods {
            static fn GetRelativeMousePositionForDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, position: __il::ByRefMut<crate::UnityEngine::Vector2>) -> bool;
            static fn GetRelativeMousePositionForRaycast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> crate::UnityEngine::Vector3;
            static fn RelativeMouseAtScaled(position: crate::UnityEngine::Vector2, displayIndex: i32) -> crate::UnityEngine::Vector3;
        }
    }
}
