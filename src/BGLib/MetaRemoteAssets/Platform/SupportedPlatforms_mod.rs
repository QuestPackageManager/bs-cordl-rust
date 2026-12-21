use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+Platform+SupportedPlatforms")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets.Platform", "SupportedPlatforms", feature = "BGLib+MetaRemoteAssets+Platform+SupportedPlatforms")]
    class SupportedPlatforms: __il::Il2CppObject {
        consts {
            Android: &'static str = "ANDROID";
            Playstation: &'static str = "PLAYSTATION";
            Windows: &'static str = "WIN_64";
        }
    }
}
