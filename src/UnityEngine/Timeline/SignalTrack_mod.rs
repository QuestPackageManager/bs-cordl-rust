use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+SignalTrack")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "SignalTrack", feature = "UnityEngine+Timeline+SignalTrack")]
    class SignalTrack: crate::UnityEngine::Timeline::MarkerTrack, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
