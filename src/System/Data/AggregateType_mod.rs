use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+AggregateType")]
cordl_type! {
    #[il2cpp("System.Data", "AggregateType")]
    enum AggregateType: i32 {
        Count = 9i32,
        First = 8i32,
        Max = 7i32,
        Mean = 5i32,
        Min = 6i32,
        None = 0i32,
        StDev = 11i32,
        Sum = 4i32,
        Var = 10i32,
    }
}
