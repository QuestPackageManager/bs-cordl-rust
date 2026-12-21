use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProbeSetIndex")]
cordl_type! {
    #[il2cpp("UnityEngine", "ProbeSetIndex", feature = "UnityEngine+ProbeSetIndex")]
    struct ProbeSetIndex {
        fields {
            pub m_Hash: crate::UnityEngine::Hash128,
            pub m_Offset: i32,
            pub m_Size: i32,
        }
    }
}
