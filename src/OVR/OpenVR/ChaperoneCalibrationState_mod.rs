use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+ChaperoneCalibrationState")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "ChaperoneCalibrationState")]
    enum ChaperoneCalibrationState: i32 {
        Error = 200i32,
        Error_BaseStationConflict = 202i32,
        Error_BaseStationUninitialized = 201i32,
        Error_CollisionBoundsInvalid = 204i32,
        Error_PlayAreaInvalid = 203i32,
        OK = 1i32,
        Warning = 100i32,
        Warning_BaseStationMayHaveMoved = 101i32,
        Warning_BaseStationRemoved = 102i32,
        Warning_SeatedBoundsInvalid = 103i32,
    }
}
