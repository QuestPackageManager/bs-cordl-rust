use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NtpLeapIndicator")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NtpLeapIndicator")]
    enum NtpLeapIndicator: i32 {
        AlarmCondition = 3i32,
        LastMinuteHas59Seconds = 2i32,
        LastMinuteHas61Seconds = 1i32,
        NoWarning = 0i32,
    }
}
