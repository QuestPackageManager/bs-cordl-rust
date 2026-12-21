use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioReferenceCountingCache")]
cordl_type! {
    #[il2cpp("", "AudioReferenceCountingCache", feature = "AudioReferenceCountingCache")]
    class AudioReferenceCountingCache: crate::GlobalNamespace::ReferenceCountingCache_2<i32, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
