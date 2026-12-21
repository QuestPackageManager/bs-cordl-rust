use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+CausalitySynchronousWork")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "CausalitySynchronousWork")]
    enum CausalitySynchronousWork: i32 {
        CompletionNotification = 0i32,
        Execution = 2i32,
        ProgressNotification = 1i32,
    }
}
