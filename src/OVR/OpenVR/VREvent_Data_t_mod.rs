use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Data_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Data_t", feature = "OVR+OpenVR+VREvent_Data_t")]
    struct VREvent_Data_t, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<32, u64>,
        }
        accessors {
            unsafe fn reserved, set_reserved: crate::OVR::OpenVR::VREvent_Reserved_t = 0x0;
            unsafe fn controller, set_controller: crate::OVR::OpenVR::VREvent_Controller_t = 0x0;
            unsafe fn mouse, set_mouse: crate::OVR::OpenVR::VREvent_Mouse_t = 0x0;
            unsafe fn scroll, set_scroll: crate::OVR::OpenVR::VREvent_Scroll_t = 0x0;
            unsafe fn process, set_process: crate::OVR::OpenVR::VREvent_Process_t = 0x0;
            unsafe fn notification, set_notification: crate::OVR::OpenVR::VREvent_Notification_t = 0x0;
            unsafe fn overlay, set_overlay: crate::OVR::OpenVR::VREvent_Overlay_t = 0x0;
            unsafe fn status, set_status: crate::OVR::OpenVR::VREvent_Status_t = 0x0;
            unsafe fn ipd, set_ipd: crate::OVR::OpenVR::VREvent_Ipd_t = 0x0;
            unsafe fn chaperone, set_chaperone: crate::OVR::OpenVR::VREvent_Chaperone_t = 0x0;
            unsafe fn performanceTest, set_performanceTest: crate::OVR::OpenVR::VREvent_PerformanceTest_t = 0x0;
            unsafe fn touchPadMove, set_touchPadMove: crate::OVR::OpenVR::VREvent_TouchPadMove_t = 0x0;
            unsafe fn seatedZeroPoseReset, set_seatedZeroPoseReset: crate::OVR::OpenVR::VREvent_SeatedZeroPoseReset_t = 0x0;
            unsafe fn screenshot, set_screenshot: crate::OVR::OpenVR::VREvent_Screenshot_t = 0x0;
            unsafe fn screenshotProgress, set_screenshotProgress: crate::OVR::OpenVR::VREvent_ScreenshotProgress_t = 0x0;
            unsafe fn applicationLaunch, set_applicationLaunch: crate::OVR::OpenVR::VREvent_ApplicationLaunch_t = 0x0;
            unsafe fn cameraSurface, set_cameraSurface: crate::OVR::OpenVR::VREvent_EditingCameraSurface_t = 0x0;
            unsafe fn messageOverlay, set_messageOverlay: crate::OVR::OpenVR::VREvent_MessageOverlay_t = 0x0;
            unsafe fn property, set_property: crate::OVR::OpenVR::VREvent_Property_t = 0x0;
            unsafe fn dualAnalog, set_dualAnalog: crate::OVR::OpenVR::VREvent_DualAnalog_t = 0x0;
            unsafe fn hapticVibration, set_hapticVibration: crate::OVR::OpenVR::VREvent_HapticVibration_t = 0x0;
            unsafe fn webConsole, set_webConsole: crate::OVR::OpenVR::VREvent_WebConsole_t = 0x0;
            unsafe fn inputBinding, set_inputBinding: crate::OVR::OpenVR::VREvent_InputBindingLoad_t = 0x0;
            unsafe fn spatialAnchor, set_spatialAnchor: crate::OVR::OpenVR::VREvent_SpatialAnchor_t = 0x0;
            unsafe fn keyboard, set_keyboard: crate::OVR::OpenVR::VREvent_Keyboard_t = 0x0;
        }
    }
}
