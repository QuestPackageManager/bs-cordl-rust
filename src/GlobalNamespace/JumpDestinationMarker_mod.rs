use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JumpDestinationMarker")]
cordl_type! {
    #[il2cpp("", "JumpDestinationMarker", feature = "JumpDestinationMarker")]
    class JumpDestinationMarker: crate::UnityEngine::Timeline::Marker {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
