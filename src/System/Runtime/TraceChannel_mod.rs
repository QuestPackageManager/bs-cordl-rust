use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+TraceChannel")]
cordl_type! {
    #[il2cpp("System.Runtime", "TraceChannel")]
    enum TraceChannel: i32 {
        Admin = 16i32,
        Analytic = 18i32,
        Application = 9i32,
        Debug = 19i32,
        Operational = 17i32,
        Perf = 20i32,
    }
}
