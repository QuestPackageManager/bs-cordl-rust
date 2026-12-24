use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomControlTrack")]
cordl_type! {
    #[il2cpp("", "CustomControlTrack", feature = "CustomControlTrack")]
    class CustomControlTrack: crate::UnityEngine::Timeline::ControlTrack, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
