use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Device+SystemInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Device", "SystemInfo", feature = "UnityEngine+Device+SystemInfo")]
    class SystemInfo: __il::Il2CppObject {
        methods {
            static fn get_deviceModel() -> __il::Gc<__il::Il2CppString>;
            static fn get_deviceType() -> crate::UnityEngine::DeviceType;
        }
    }
}
