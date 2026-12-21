use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+AnalyticsSystemModeEnum")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "AnalyticsSystemModeEnum")]
    enum AnalyticsSystemModeEnum: i32 {
        ACTIVE = 0i32,
        DISABLED = 2i32,
        PAUSED = 1i32,
        UNINITIALIZED = 3i32,
    }
}
