use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CreateServerFormData")]
cordl_type! {
    #[il2cpp("", "CreateServerFormData", feature = "CreateServerFormData")]
    struct CreateServerFormData {
        fields {
            pub usePassword: bool,
            pub password: __il::Gc<__il::Il2CppString>,
            pub maxPlayers: i32,
            pub allowInviteOthers: bool,
            pub netDiscoverable: bool,
            pub difficulties: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub modifiers: crate::GlobalNamespace::GameplayModifierMask,
            pub songPacks: crate::GlobalNamespace::SongPackMask,
            pub gameplayServerMode: crate::GlobalNamespace::GameplayServerMode,
            pub songSelectionMode: crate::GlobalNamespace::SongSelectionMode,
            pub gameplayServerControlSettings: crate::GlobalNamespace::GameplayServerControlSettings,
        }
    }
}
