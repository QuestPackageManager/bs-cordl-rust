use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidHingeAngle")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidHingeAngle", feature = "UnityEngine+InputSystem+Android+AndroidHingeAngle")]
    class AndroidHingeAngle: crate::UnityEngine::InputSystem::HingeAngle {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
