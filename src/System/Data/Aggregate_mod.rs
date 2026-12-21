use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Aggregate")]
cordl_type! {
    #[il2cpp("System.Data", "Aggregate")]
    enum Aggregate: i32 {
        Avg = 31i32,
        Count = 34i32,
        Max = 33i32,
        Min = 32i32,
        None = -1i32,
        StDev = 35i32,
        Sum = 30i32,
        Var = 37i32,
    }
}
