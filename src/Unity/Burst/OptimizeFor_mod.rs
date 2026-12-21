use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+OptimizeFor")]
cordl_type! {
    #[il2cpp("Unity.Burst", "OptimizeFor")]
    enum OptimizeFor: i32 {
        Balanced = 4i32,
        Default = 0i32,
        FastCompilation = 3i32,
        Performance = 1i32,
        Size = 2i32,
    }
}
