use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+MessageArguments")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "MessageArguments", feature = "UnityEngine+Audio+MessageArguments")]
    struct MessageArguments {
        fields {
            pub Context: __il::Gc<__il::Il2CppObject>,
            pub MessageData: __il::Gc<__il::Il2CppObject>,
            pub _cordl_Self: crate::Unity::Audio::Handle,
            pub StatusReturn: crate::UnityEngine::Audio::ProcessorInstance_Response,
        }
    }
}
