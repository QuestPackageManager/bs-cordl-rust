use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+IOptionalAvatarDataProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "IOptionalAvatarDataProvider", feature = "BeatSaber+AvatarCore+IOptionalAvatarDataProvider")]
    interface IOptionalAvatarDataProvider, contract = IOptionalAvatarDataProvider_Methods {
        methods {
            virtual(4) fn SetDisplayContext(avatarDisplayContext: crate::BeatSaber::AvatarCore::AvatarDisplayContext);
            virtual(2) fn add_dataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::OptionalAvatarData>>);
            virtual(0) fn get_currentData() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::BeatSaber::AvatarCore::OptionalAvatarData>>;
            virtual(1) fn get_playbackDelayMs() -> i64;
            virtual(3) fn remove_dataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::OptionalAvatarData>>);
        }
    }
}
