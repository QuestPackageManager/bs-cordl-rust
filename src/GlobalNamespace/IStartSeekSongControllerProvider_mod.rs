use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IStartSeekSongControllerProvider")]
cordl_type! {
    #[il2cpp("", "IStartSeekSongControllerProvider", feature = "IStartSeekSongControllerProvider")]
    interface IStartSeekSongControllerProvider, contract = IStartSeekSongControllerProvider_Methods {
        methods {
            virtual(0) fn get_songController() -> __il::Gc<crate::GlobalNamespace::IStartSeekSongController>;
        }
    }
}
