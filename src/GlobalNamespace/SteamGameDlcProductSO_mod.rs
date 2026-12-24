use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SteamGameDlcProductSO")]
cordl_type! {
    #[il2cpp("", "SteamGameDlcProductSO", feature = "SteamGameDlcProductSO")]
    class SteamGameDlcProductSO: crate::GlobalNamespace::GameDlcProductSO, marker = UnityObject {
        fields {
            pub _appId: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_appId() -> u32;
        }
    }
}
