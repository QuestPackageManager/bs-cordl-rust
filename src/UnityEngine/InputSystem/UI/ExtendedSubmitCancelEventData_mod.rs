use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+ExtendedSubmitCancelEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "ExtendedSubmitCancelEventData", feature = "UnityEngine+InputSystem+UI+ExtendedSubmitCancelEventData")]
    class ExtendedSubmitCancelEventData: crate::UnityEngine::EventSystems::BaseEventData {
        implements {
            crate::UnityEngine::InputSystem::UI::INavigationEventData,
        }
        fields {
            pub _device_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
        }
        methods {
            ctor fn New(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            inst fn _ctor(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>) = ".ctor";
            inst fn get_device() -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn set_device(value: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
        }
    }
}
