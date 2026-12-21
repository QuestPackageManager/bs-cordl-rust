use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioManagerTestProxy")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioManagerTestProxy", feature = "UnityEngine+Audio+AudioManagerTestProxy")]
    class AudioManagerTestProxy: __il::Il2CppObject {
        methods {
            static fn ComputeAudibilityConsistency() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
