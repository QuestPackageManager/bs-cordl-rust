use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+Sources+ValueTaskSourceOnCompletedFlags")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks.Sources", "ValueTaskSourceOnCompletedFlags")]
    enum ValueTaskSourceOnCompletedFlags: i32 {
        FlowExecutionContext = 2i32,
        None = 0i32,
        UseSchedulingContext = 1i32,
    }
}
