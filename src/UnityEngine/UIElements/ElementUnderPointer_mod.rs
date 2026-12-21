use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ElementUnderPointer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ElementUnderPointer", feature = "UnityEngine+UIElements+ElementUnderPointer")]
    class ElementUnderPointer: __il::Il2CppObject {
        fields {
            pub m_PendingTopElementUnderPointer: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_TopElementUnderPointer: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_TriggerEvent: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::IPointerOrMouseEvent>>>,
            pub m_PickingPointerPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub m_IsPrimaryPointer: __il::Gc<__il::Il2CppArray<bool>>,
            pub m_IsPickingPointerTemporaries: __il::Gc<__il::Il2CppArray<bool>>,
        }
        methods {
            inst fn CommitElementUnderPointers(dispatcher: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>, contextType: crate::UnityEngine::UIElements::ContextType) -> bool;
            inst fn GetEventPointerPosition(triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> crate::UnityEngine::Vector2;
            inst fn GetTopElementUnderPointer_ByRefMut_ByRefMut0(pointerId: i32, pickPosition: __il::ByRefMut<crate::UnityEngine::Vector2>, isTemporary: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "GetTopElementUnderPointer";
            inst fn GetTopElementUnderPointer_i32_1(pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "GetTopElementUnderPointer";
            ctor fn New();
            inst fn RemoveElementUnderPointer(elementToRemove: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn SetElementUnderPointer_EventBase1(newElementUnderPointer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, pointerId: i32, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = "SetElementUnderPointer";
            inst fn SetElementUnderPointer_EventBase__cordl_bool2(newElementUnderPointer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, pointerId: i32, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>, temporary: bool) = "SetElementUnderPointer";
            inst fn SetElementUnderPointer_Vector2_0(newElementUnderPointer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, pointerId: i32, pointerPos: crate::UnityEngine::Vector2) = "SetElementUnderPointer";
            inst fn SetTemporaryElementUnderPointer(newElementUnderPointer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, pointerId: i32, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn _ctor() = ".ctor";
        }
    }
}
