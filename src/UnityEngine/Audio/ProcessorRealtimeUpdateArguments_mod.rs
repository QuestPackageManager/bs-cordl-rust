use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorRealtimeUpdateArguments")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorRealtimeUpdateArguments", feature = "UnityEngine+Audio+ProcessorRealtimeUpdateArguments")]
    struct ProcessorRealtimeUpdateArguments {
        fields {
            pub Access: crate::UnityEngine::Audio::RealtimeAccess,
            pub Head: __il::Gc<__il::Il2CppObject>,
            pub _cordl_Self: crate::Unity::Audio::Handle,
        }
    }
}
