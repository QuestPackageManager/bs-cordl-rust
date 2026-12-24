use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+IAvatarVisualDataProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "IAvatarVisualDataProvider", feature = "BeatSaber+AvatarCore+IAvatarVisualDataProvider")]
    interface IAvatarVisualDataProvider, contract = IAvatarVisualDataProvider_Methods {
        methods {
            virtual(2) fn add_visualDataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerAvatarsData>>);
            virtual(0) fn get_avatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
            virtual(1) fn get_isVisualDataResolved() -> bool;
            virtual(3) fn remove_visualDataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerAvatarsData>>);
        }
    }
}
