use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidCompensateDirectionProcessor"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidCompensateDirectionProcessor", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidCompensateDirectionProcessor")]
    class AndroidCompensateDirectionProcessor: crate::UnityEngine::InputSystem::Processors::CompensateDirectionProcessor {
        consts {
            kAccelerationMultiplier: f32 = -0.10197162f32;
            kSensorStandardGravity: f32 = 9.80665f32;
        }
        methods {
            ctor fn New();
            virtual(7) fn Process(vector: crate::UnityEngine::Vector3, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::Vector3;
            inst fn _ctor() = ".ctor";
        }
    }
}
