use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+TimeoutHelper")]
cordl_type! {
    #[il2cpp("System.Threading", "TimeoutHelper", feature = "System+Threading+TimeoutHelper")]
    class TimeoutHelper: __il::Il2CppObject {
        methods {
            static fn GetTime() -> u32;
            static fn UpdateTimeOut(startTime: u32, originalWaitMillisecondsTimeout: i32) -> i32;
        }
    }
}
