use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+BaseRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "BaseRaycaster", feature = "UnityEngine+EventSystems+BaseRaycaster")]
    class BaseRaycaster: crate::UnityEngine::EventSystems::UIBehaviour, contract = BaseRaycaster_Methods, marker = UnityObject {
        fields {
            pub m_RootRaycaster: __il::Gc<crate::UnityEngine::EventSystems::BaseRaycaster>,
        }
        methods {
            ctor fn New();
            virtual(15) fn OnCanvasHierarchyChanged();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(12) fn OnTransformParentChanged();
            abstract(17) fn Raycast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            abstract(18) fn get_eventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            virtual(19) fn get_priority() -> i32;
            virtual(21) fn get_renderOrderPriority() -> i32;
            inst fn get_rootRaycaster() -> __il::Gc<crate::UnityEngine::EventSystems::BaseRaycaster>;
            virtual(20) fn get_sortOrderPriority() -> i32;
        }
    }
}
