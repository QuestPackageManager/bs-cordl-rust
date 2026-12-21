use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+PerformanceNotificationLevel"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Extensions.PerformanceSettings", "PerformanceNotificationLevel")]
    enum PerformanceNotificationLevel: i32 {
        Impaired = 75i32,
        Normal = 0i32,
        Warning = 25i32,
    }
}
