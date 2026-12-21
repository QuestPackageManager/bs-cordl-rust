use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SteamNetworkPlayerModel")]
cordl_type! {
    #[il2cpp("", "SteamNetworkPlayerModel", feature = "SteamNetworkPlayerModel")]
    class SteamNetworkPlayerModel: crate::GlobalNamespace::PlatformNetworkPlayerModel {
        implements {
            crate::GlobalNamespace::INetworkPlayerModel,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
