use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+IAvatarSystem")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "IAvatarSystem", feature = "BeatSaber+AvatarCore+IAvatarSystem")]
    interface IAvatarSystem {
        implements {
            crate::BeatSaber::AvatarCore::IAvatarSystemMetadata,
        }
        methods {
            virtual(9) fn CreateDefaultAvatarIfUserCreatedAvatarDoesNotExist() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(11) fn DeleteUserCreatedAvatar();
            virtual(8) fn GetMultiplayerAvatarOptionalDataProvider() -> __il::Gc<crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider>;
            virtual(7) fn GetMultiplayerAvatarsData() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::MultiplayerAvatarData>>;
            virtual(4) fn InstantiateAvatar(avatarDisplayContext: crate::BeatSaber::AvatarCore::AvatarDisplayContext, levelOfDetail: i32, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::Avatar>>>;
            virtual(5) fn InstantiateAvatarEditorUI(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>>>;
            virtual(6) fn InstantiateAvatarSelectionView(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::AvatarSelectionView>>>;
            virtual(10) fn __GetRandomizedMultiplayerAvatarsData() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::MultiplayerAvatarData>>;
            virtual(1) fn get_isFallbackSystem() -> bool;
            virtual(0) fn get_selectableByUser() -> bool;
            virtual(2) fn get_selectionSortOrder() -> i32;
            virtual(3) fn get_supportedOptionalAvatarDataTypes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<u32>>;
        }
    }
}
