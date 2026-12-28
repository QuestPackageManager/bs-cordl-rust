use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRButtonId")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRButtonId")]
    enum EVRButtonId: i32 {
        k_EButton_System = 0i32,
        k_EButton_ApplicationMenu = 1i32,
        k_EButton_Dashboard_Back = 2i32,
        k_EButton_DPad_Left = 3i32,
        k_EButton_DPad_Up = 4i32,
        k_EButton_DPad_Right = 5i32,
        k_EButton_DPad_Down = 6i32,
        k_EButton_A = 7i32,
        k_EButton_ProximitySensor = 31i32,
        k_EButton_Axis0 = 32i32,
        k_EButton_Axis1 = 33i32,
        k_EButton_Axis2 = 34i32,
        k_EButton_Axis3 = 35i32,
        k_EButton_Axis4 = 36i32,
        k_EButton_Max = 64i32,
        ;
        k_EButton_Knuckles_B = k_EButton_ApplicationMenu,
        k_EButton_Grip = k_EButton_Dashboard_Back,
        k_EButton_Knuckles_A = k_EButton_Dashboard_Back,
        k_EButton_SteamVR_Touchpad = k_EButton_Axis0,
        k_EButton_SteamVR_Trigger = k_EButton_Axis1,
        k_EButton_Knuckles_JoyStick = k_EButton_Axis3,
    }
}
