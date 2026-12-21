use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SyncTimeProvider")]
cordl_type! {
    #[il2cpp("", "SyncTimeProvider", feature = "SyncTimeProvider")]
    class SyncTimeProvider: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ITimeProvider,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_time() -> i64;
        }
    }
}
