use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+OnScreen+OnScreenButton")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.OnScreen", "OnScreenButton", feature = "UnityEngine+InputSystem+OnScreen+OnScreenButton")]
    class OnScreenButton: crate::UnityEngine::InputSystem::OnScreen::OnScreenControl, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerDownHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
        }
        fields {
            pub m_ControlPath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_controlPathInternal() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn set_controlPathInternal(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
