use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+StaticAvatarVisualDataProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "StaticAvatarVisualDataProvider", feature = "BeatSaber+AvatarCore+StaticAvatarVisualDataProvider")]
    class StaticAvatarVisualDataProvider: __il::Il2CppObject {
        implements {
            crate::BeatSaber::AvatarCore::IAvatarVisualDataProvider,
        }
        fields {
            pub _avatarsData: crate::GlobalNamespace::MultiplayerAvatarsData,
        }
        methods {
            ctor fn New(avatarsData: crate::GlobalNamespace::MultiplayerAvatarsData);
            inst fn _ctor(avatarsData: crate::GlobalNamespace::MultiplayerAvatarsData) = ".ctor";
            inst fn add_visualDataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerAvatarsData>>);
            inst fn get_avatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
            inst fn get_isVisualDataResolved() -> bool;
            inst fn remove_visualDataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerAvatarsData>>);
        }
    }
}
