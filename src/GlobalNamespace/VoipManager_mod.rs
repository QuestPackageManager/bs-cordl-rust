use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VoipManager")]
cordl_type! {
    #[il2cpp("", "VoipManager", feature = "VoipManager")]
    class VoipManager: crate::UnityEngine::MonoBehaviour {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
