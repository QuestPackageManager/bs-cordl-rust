use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+VRDeviceActiveControllersAnalytic")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "VRDeviceActiveControllersAnalytic", feature = "UnityEngine+Analytics+VRDeviceActiveControllersAnalytic")]
    class VRDeviceActiveControllersAnalytic: crate::UnityEngine::Analytics::VRDeviceAnalyticBase {
        fields {
            pub vr_active_controllers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            static fn CreateVRDeviceActiveControllersAnalytic() -> __il::Gc<crate::UnityEngine::Analytics::VRDeviceActiveControllersAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
