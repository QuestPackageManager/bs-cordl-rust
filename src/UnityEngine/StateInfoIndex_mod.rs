use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+StateInfoIndex")]
cordl_type! {
    #[il2cpp("UnityEngine", "StateInfoIndex")]
    enum StateInfoIndex: i32 {
        CurrentState = 0i32,
        ExitState = 2i32,
        InterruptedState = 3i32,
        NextState = 1i32,
    }
}
