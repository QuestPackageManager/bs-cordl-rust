use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+Imu_OffScaleFlags")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "Imu_OffScaleFlags")]
    enum Imu_OffScaleFlags: i32 {
        OffScale_AccelX = 1i32,
        OffScale_AccelY = 2i32,
        OffScale_AccelZ = 4i32,
        OffScale_GyroX = 8i32,
        OffScale_GyroY = 16i32,
        OffScale_GyroZ = 32i32,
    }
}
