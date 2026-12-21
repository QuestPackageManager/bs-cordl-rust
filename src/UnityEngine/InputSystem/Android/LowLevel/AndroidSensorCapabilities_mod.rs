use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidSensorCapabilities")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidSensorCapabilities", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidSensorCapabilities")]
    struct AndroidSensorCapabilities {
        fields {
            pub sensorType: crate::UnityEngine::InputSystem::Android::LowLevel::AndroidSensorType,
        }
        methods {
            static fn FromJson(json: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Android::LowLevel::AndroidSensorCapabilities;
            inst fn ToJson() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
