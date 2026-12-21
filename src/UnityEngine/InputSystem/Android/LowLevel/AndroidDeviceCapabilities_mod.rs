use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidDeviceCapabilities")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidDeviceCapabilities", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidDeviceCapabilities")]
    struct AndroidDeviceCapabilities {
        fields {
            pub deviceDescriptor: __il::Gc<__il::Il2CppString>,
            pub productId: i32,
            pub vendorId: i32,
            pub isVirtual: bool,
            pub motionAxes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Android::LowLevel::AndroidAxis>>,
            pub inputSources: crate::UnityEngine::InputSystem::Android::LowLevel::AndroidInputSource,
        }
        methods {
            static fn FromJson(json: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Android::LowLevel::AndroidDeviceCapabilities;
            inst fn ToJson() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
