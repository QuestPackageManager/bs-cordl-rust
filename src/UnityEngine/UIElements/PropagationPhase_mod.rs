use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PropagationPhase")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PropagationPhase")]
    enum PropagationPhase: i32 {
        AtTarget = 2i32,
        BubbleUp = 3i32,
        DefaultAction = 4i32,
        DefaultActionAtTarget = 5i32,
        None = 0i32,
        TrickleDown = 1i32,
    }
}
