use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidProximity")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidProximity", feature = "UnityEngine+InputSystem+Android+AndroidProximity")]
    class AndroidProximity: crate::UnityEngine::InputSystem::ProximitySensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
