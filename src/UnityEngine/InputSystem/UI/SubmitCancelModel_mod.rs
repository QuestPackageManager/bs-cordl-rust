use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+SubmitCancelModel")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "SubmitCancelModel", feature = "UnityEngine+InputSystem+UI+SubmitCancelModel")]
    struct SubmitCancelModel {
        fields {
            pub eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>,
            pub device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
        }
    }
}
