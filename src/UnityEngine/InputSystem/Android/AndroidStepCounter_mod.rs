use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidStepCounter")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidStepCounter", feature = "UnityEngine+InputSystem+Android+AndroidStepCounter")]
    class AndroidStepCounter: crate::UnityEngine::InputSystem::StepCounter {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
