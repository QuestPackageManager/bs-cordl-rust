use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+AnyKeyControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "AnyKeyControl", feature = "UnityEngine+InputSystem+Controls+AnyKeyControl")]
    class AnyKeyControl: crate::UnityEngine::InputSystem::Controls::ButtonControl {
        methods {
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> f32;
            inst fn _ctor() = ".ctor";
        }
    }
}
