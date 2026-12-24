use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+IAvatarSystem")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "IAvatarSystem", feature = "BeatSaber+AvatarCore+IAvatarSystem")]
    interface IAvatarSystem, contract = IAvatarSystem_Methods {
        implements {
            crate::BeatSaber::AvatarCore::IAvatarSystemMetadata,
        }
        methods {
            virtual(11) fn CreateDefaultAvatarIfUserCreatedAvatarDoesNotExist() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(13) fn DeleteUserCreatedAvatar();
            virtual(10) fn GetMultiplayerAvatarOptionalDataProvider() -> __il::Gc<crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider>;
            virtual(9) fn GetMultiplayerAvatarsData() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::MultiplayerAvatarData>>;
            virtual(6) fn InstantiateAvatar(avatarDisplayContext: crate::BeatSaber::AvatarCore::AvatarDisplayContext, levelOfDetail: i32, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::Avatar>>>;
            virtual(7) fn InstantiateAvatarEditorUI(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>>>;
            virtual(8) fn InstantiateAvatarSelectionView(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::AvatarSelectionView>>>;
            virtual(12) fn __GetRandomizedMultiplayerAvatarsData() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::MultiplayerAvatarData>>;
            virtual(0) fn add_avatarDidChangeEvent(value: __il::Gc<crate::System::Action>);
            virtual(3) fn get_isFallbackSystem() -> bool;
            virtual(2) fn get_selectableByUser() -> bool;
            virtual(4) fn get_selectionSortOrder() -> i32;
            virtual(5) fn get_supportedOptionalAvatarDataTypes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<u32>>;
            virtual(1) fn remove_avatarDidChangeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
