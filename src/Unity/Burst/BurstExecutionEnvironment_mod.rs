use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+BurstExecutionEnvironment")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstExecutionEnvironment")]
    enum BurstExecutionEnvironment: i32 {
        Default = 0i32,
        Deterministic = 1i32,
        ;
        NonDeterministic = Default,
    }
}
