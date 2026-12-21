use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+RealtimeAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "RealtimeAccess", feature = "UnityEngine+Audio+RealtimeAccess")]
    struct RealtimeAccess {
        fields {
            pub m_Realtime: __il::Gc<__il::Il2CppObject>,
            pub m_Frame: i32,
            pub m_DTM: i32,
        }
        methods {
            inst fn get_IsCreated() -> bool;
        }
    }
}
