use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BatteryStatus")]
cordl_type! {
    #[il2cpp("UnityEngine", "BatteryStatus")]
    enum BatteryStatus: i32 {
        Charging = 1i32,
        Discharging = 2i32,
        Full = 4i32,
        NotCharging = 3i32,
        Unknown = 0i32,
    }
}
