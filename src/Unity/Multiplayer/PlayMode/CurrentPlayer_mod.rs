use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Multiplayer+PlayMode+CurrentPlayer")]
cordl_type! {
    #[il2cpp("Unity.Multiplayer.PlayMode", "CurrentPlayer", feature = "Unity+Multiplayer+PlayMode+CurrentPlayer")]
    class CurrentPlayer: __il::Il2CppObject {
        methods {
            static fn ReloadLatestTagsOnEnterPlaymode();
        }
    }
}
