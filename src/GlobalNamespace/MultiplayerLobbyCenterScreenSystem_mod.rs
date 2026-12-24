use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyCenterScreenSystem")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyCenterScreenSystem", feature = "MultiplayerLobbyCenterScreenSystem")]
    class MultiplayerLobbyCenterScreenSystem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
