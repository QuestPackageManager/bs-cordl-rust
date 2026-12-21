use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorExtensions", feature = "UnityEngine+Audio+ProcessorExtensions")]
    class ProcessorExtensions: __il::Il2CppObject {
        methods {
            static fn CAllocChunk<T>() -> __il::Gc<__il::Il2CppObject>;
            static fn DispatchGenericControl<TControl, TRealtime>(control: __il::ByRefMut<TControl>, realtime: __il::ByRefMut<TRealtime>, header: __il::ByRef<crate::UnityEngine::Audio::ProcessorHeader>, additionalPtr: __il::Gc<__il::Il2CppObject>, function: crate::UnityEngine::Audio::ControlFunction);
            static fn DispatchGenericProcessor<T>(processor: __il::ByRefMut<T>, header: __il::ByRef<crate::UnityEngine::Audio::ProcessorHeader>, additionalPtr: __il::Gc<__il::Il2CppObject>, function: crate::UnityEngine::Audio::ProcessorFunction);
        }
    }
}
