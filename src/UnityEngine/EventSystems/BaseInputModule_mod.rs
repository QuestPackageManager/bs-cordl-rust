use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+BaseInputModule")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "BaseInputModule", feature = "UnityEngine+EventSystems+BaseInputModule")]
    class BaseInputModule: crate::UnityEngine::EventSystems::UIBehaviour, contract = BaseInputModule_Methods, marker = UnityObject {
        fields {
            pub m_RaycastResultCache: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>,
            pub m_SendPointerHoverToParent: bool,
            pub m_AxisEventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>,
            pub m_EventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>,
            pub m_BaseEventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>,
            pub m_InputOverride: __il::Gc<crate::UnityEngine::EventSystems::BaseInput>,
            pub m_DefaultInput: __il::Gc<crate::UnityEngine::EventSystems::BaseInput>,
        }
        methods {
            virtual(23) fn ActivateModule();
            virtual(27) fn ConvertPointerEventScrollDeltaToTicks(scrollDelta: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            virtual(26) fn ConvertUIToolkitPointerId(sourcePointerData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> i32;
            virtual(22) fn DeactivateModule();
            static fn DetermineMoveDirection_f32_1(x: f32, y: f32, deadZone: f32) -> crate::UnityEngine::EventSystems::MoveDirection = "DetermineMoveDirection";
            static fn DetermineMoveDirection_f32_f32_0(x: f32, y: f32) -> crate::UnityEngine::EventSystems::MoveDirection = "DetermineMoveDirection";
            static fn FindCommonRoot(g1: __il::Gc<crate::UnityEngine::GameObject>, g2: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn FindFirstRaycast(candidates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>) -> crate::UnityEngine::EventSystems::RaycastResult;
            virtual(18) fn GetAxisEventData(x: f32, y: f32, moveDeadZone: f32) -> __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>;
            virtual(19) fn GetBaseEventData() -> __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>;
            virtual(28) fn GetNavigationEventDeviceType(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) -> crate::UnityEngine::EventSystems::NavigationDeviceType;
            inst fn HandlePointerExitAndEnter(currentPointerData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, newEnterTarget: __il::Gc<crate::UnityEngine::GameObject>);
            virtual(25) fn IsModuleSupported() -> bool;
            virtual(20) fn IsPointerOverGameObject(pointerId: i32) -> bool;
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            abstract(17) fn Process();
            virtual(21) fn ShouldActivateModule() -> bool;
            virtual(24) fn UpdateModule();
            inst fn _ctor() = ".ctor";
            inst fn get_eventSystem() -> __il::Gc<crate::UnityEngine::EventSystems::EventSystem>;
            inst fn get_input() -> __il::Gc<crate::UnityEngine::EventSystems::BaseInput>;
            inst fn get_inputOverride() -> __il::Gc<crate::UnityEngine::EventSystems::BaseInput>;
            inst fn get_sendPointerHoverToParent() -> bool;
            inst fn set_inputOverride(value: __il::Gc<crate::UnityEngine::EventSystems::BaseInput>);
            inst fn set_sendPointerHoverToParent(value: bool);
        }
    }
}
