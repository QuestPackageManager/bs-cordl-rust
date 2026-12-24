use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioBehaviour", feature = "UnityEngine+AudioBehaviour")]
    class AudioBehaviour: crate::UnityEngine::Behaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
