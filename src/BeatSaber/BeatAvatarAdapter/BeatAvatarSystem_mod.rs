use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarAdapter+BeatAvatarSystem")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter", "BeatAvatarSystem", feature = "BeatSaber+BeatAvatarAdapter+BeatAvatarSystem")]
    class BeatAvatarSystem: crate::BeatSaber::AvatarCore::AvatarSystem {
        fields {
            pub _avatarDataModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarDataModel>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _settings: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::BeatAvatarSystemSettings>,
        }
        methods {
            virtual(24) fn CreateDefaultAvatarIfUserCreatedAvatarDoesNotExist() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(26) fn DeleteUserCreatedAvatar();
            virtual(23) fn GetMultiplayerAvatarOptionalDataProvider() -> __il::Gc<crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider>;
            virtual(22) fn GetMultiplayerAvatarsData() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::MultiplayerAvatarData>>;
            virtual(19) fn InstantiateAvatar(avatarDisplayContext: crate::BeatSaber::AvatarCore::AvatarDisplayContext, levelOfDetail: i32, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::Avatar>>>;
            virtual(20) fn InstantiateAvatarEditorUI(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>>>;
            virtual(21) fn InstantiateAvatarSelectionView(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::AvatarSelectionView>>>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, model: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarDataModel>, settings: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::BeatAvatarSystemSettings>);
            virtual(25) fn __GetRandomizedMultiplayerAvatarsData() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::MultiplayerAvatarData>>;
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, model: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarDataModel>, settings: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::BeatAvatarSystemSettings>) = ".ctor";
            virtual(18) fn get_avatarCreated() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
        }
    }
}
