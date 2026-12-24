use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioResource")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioResource", feature = "UnityEngine+Audio+AudioResource")]
    class AudioResource: crate::UnityEngine::Object, contract = AudioResource_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
