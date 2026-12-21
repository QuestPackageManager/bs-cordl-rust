use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+XRDeviceDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "XRDeviceDescriptor", feature = "UnityEngine+InputSystem+XR+XRDeviceDescriptor")]
    class XRDeviceDescriptor: __il::Il2CppObject {
        fields {
            pub deviceName: __il::Gc<__il::Il2CppString>,
            pub manufacturer: __il::Gc<__il::Il2CppString>,
            pub serialNumber: __il::Gc<__il::Il2CppString>,
            pub characteristics: crate::UnityEngine::XR::InputDeviceCharacteristics,
            pub deviceId: i32,
            pub inputFeatures: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::XR::XRFeatureDescriptor>>,
        }
        methods {
            static fn FromJson(json: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::XR::XRDeviceDescriptor>;
            ctor fn New();
            inst fn ToJson() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
