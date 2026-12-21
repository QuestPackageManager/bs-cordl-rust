use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerMovementType")]
cordl_type! {
    #[il2cpp("", "MockPlayerMovementType")]
    enum MockPlayerMovementType: i32 {
        AI = 0i32,
        MirrorPlayer = 1i32,
        Recording = 2i32,
    }
}
