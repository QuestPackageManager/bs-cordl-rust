use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+CausalityTraceLevel")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "CausalityTraceLevel")]
    enum CausalityTraceLevel: i32 {
        Important = 1i32,
        Required = 0i32,
        Verbose = 2i32,
    }
}
