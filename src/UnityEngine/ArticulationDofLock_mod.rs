use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ArticulationDofLock")]
cordl_type! {
    #[il2cpp("UnityEngine", "ArticulationDofLock")]
    enum ArticulationDofLock: i32 {
        FreeMotion = 2i32,
        LimitedMotion = 1i32,
        LockedMotion = 0i32,
    }
}
