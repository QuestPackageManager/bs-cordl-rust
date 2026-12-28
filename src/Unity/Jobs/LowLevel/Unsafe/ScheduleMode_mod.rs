use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+LowLevel+Unsafe+ScheduleMode")]
cordl_type! {
    #[il2cpp("Unity.Jobs.LowLevel.Unsafe", "ScheduleMode")]
    enum ScheduleMode: i32 {
        Run = 0i32,
        Batched = 1i32,
        Single = 2i32,
        ;
        Parallel = Batched,
    }
}
