use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+MessageExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "MessageExtensions", feature = "UnityEngine+Audio+MessageExtensions")]
    class MessageExtensions: __il::Il2CppObject {
        methods {
            static fn Get<T>(message: __il::ByRef<crate::UnityEngine::Audio::ProcessorInstance_Message>) -> T;
            static fn SendMessage<T>(context: crate::UnityEngine::Audio::ControlContext, processorInstance: crate::UnityEngine::Audio::ProcessorInstance, message: T) -> crate::UnityEngine::Audio::ProcessorInstance_Response;
        }
    }
}
