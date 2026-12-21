use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidCompensateRotationProcessor"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidCompensateRotationProcessor", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidCompensateRotationProcessor")]
    class AndroidCompensateRotationProcessor: crate::UnityEngine::InputSystem::Processors::CompensateRotationProcessor {
        methods {
            ctor fn New();
            virtual(7) fn Process(value: crate::UnityEngine::Quaternion, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::Quaternion;
            inst fn _ctor() = ".ctor";
        }
    }
}
