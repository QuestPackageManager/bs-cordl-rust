use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+DSPConfiguration")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "DSPConfiguration", feature = "UnityEngine+Audio+DSPConfiguration")]
    struct DSPConfiguration, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn get_bufferSize() -> i32;
        }
    }
}
