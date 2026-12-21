use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+Allocator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Allocator")]
    enum Allocator: i32 {
        AudioKernel = 5i32,
        Domain = 6i32,
        FirstUserIndex = 64i32,
        Invalid = 0i32,
        None = 1i32,
        Persistent = 4i32,
        Temp = 2i32,
        TempJob = 3i32,
    }
}
