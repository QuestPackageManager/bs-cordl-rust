use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ThreadState")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadState")]
    enum ThreadState: i32 {
        AbortRequested = 128i32,
        Aborted = 256i32,
        Background = 4i32,
        Running = 0i32,
        StopRequested = 1i32,
        Stopped = 16i32,
        SuspendRequested = 2i32,
        Suspended = 64i32,
        Unstarted = 8i32,
        WaitSleepJoin = 32i32,
    }
}
