use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+INavigationEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "INavigationEventData", feature = "UnityEngine+InputSystem+UI+INavigationEventData")]
    interface INavigationEventData, contract = INavigationEventData_Methods {
        methods {
            virtual(0) fn get_device() -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
        }
    }
}
