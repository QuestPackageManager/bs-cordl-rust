use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+Physics2DRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "Physics2DRaycaster", feature = "UnityEngine+EventSystems+Physics2DRaycaster")]
    class Physics2DRaycaster: crate::UnityEngine::EventSystems::PhysicsRaycaster, marker = UnityObject {
        fields {
            pub m_Hits: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>,
        }
        methods {
            ctor fn New();
            virtual(17) fn Raycast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
