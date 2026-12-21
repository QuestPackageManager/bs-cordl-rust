use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+ExtendedAxisEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "ExtendedAxisEventData", feature = "UnityEngine+InputSystem+UI+ExtendedAxisEventData")]
    class ExtendedAxisEventData: crate::UnityEngine::EventSystems::AxisEventData {
        methods {
            ctor fn New(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>) = ".ctor";
        }
    }
}
