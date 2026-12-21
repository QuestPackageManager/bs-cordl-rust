use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CullingGroupEvent")]
cordl_type! {
    #[il2cpp("UnityEngine", "CullingGroupEvent", feature = "UnityEngine+CullingGroupEvent")]
    struct CullingGroupEvent {
        fields {
            pub m_Index: i32,
            pub m_PrevState: u8,
            pub m_ThisState: u8,
        }
    }
}
