use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRApplicationTransitionState")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRApplicationTransitionState")]
    enum EVRApplicationTransitionState: i32 {
        VRApplicationTransition_NewAppLaunched = 20i32,
        VRApplicationTransition_None = 0i32,
        VRApplicationTransition_OldAppQuitSent = 10i32,
        VRApplicationTransition_WaitingForExternalLaunch = 11i32,
    }
}
