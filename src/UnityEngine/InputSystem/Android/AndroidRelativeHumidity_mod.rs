use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidRelativeHumidity")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidRelativeHumidity", feature = "UnityEngine+InputSystem+Android+AndroidRelativeHumidity")]
    class AndroidRelativeHumidity: crate::UnityEngine::InputSystem::HumiditySensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
