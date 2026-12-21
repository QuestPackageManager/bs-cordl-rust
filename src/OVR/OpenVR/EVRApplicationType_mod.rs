use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRApplicationType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRApplicationType")]
    enum EVRApplicationType: i32 {
        VRApplication_Background = 3i32,
        VRApplication_Bootstrapper = 7i32,
        VRApplication_Max = 8i32,
        VRApplication_Other = 0i32,
        VRApplication_Overlay = 2i32,
        VRApplication_Scene = 1i32,
        VRApplication_SteamWatchdog = 6i32,
        VRApplication_Utility = 4i32,
        VRApplication_VRMonitor = 5i32,
    }
}
