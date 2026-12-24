use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarSystem")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarSystem", feature = "BeatSaber+AvatarCore+AvatarSystem")]
    class AvatarSystem: __il::Il2CppObject, contract = AvatarSystem_Methods {
        implements {
            crate::BeatSaber::AvatarCore::IAvatarSystem,
            crate::BeatSaber::AvatarCore::IAvatarSystemMetadata,
        }
        fields {
            pub avatarDidChangeEvent: __il::Gc<crate::System::Action>,
            pub _typeIdentifier: crate::BeatSaber::AvatarCore::AvatarSystemIdentifier,
            pub _supportedOptionalAvatarDataTypes: __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<u32>>,
            pub _isFallbackSystem: bool,
            pub _selectionSortOrder: i32,
            pub _selectableByUser: bool,
        }
        methods {
            abstract(26) fn CreateDefaultAvatarIfUserCreatedAvatarDoesNotExist() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            abstract(28) fn DeleteUserCreatedAvatar();
            abstract(25) fn GetMultiplayerAvatarOptionalDataProvider() -> __il::Gc<crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider>;
            abstract(24) fn GetMultiplayerAvatarsData() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::MultiplayerAvatarData>>;
            abstract(21) fn InstantiateAvatar(avatarDisplayContext: crate::BeatSaber::AvatarCore::AvatarDisplayContext, levelOfDetail: i32, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::Avatar>>>;
            abstract(22) fn InstantiateAvatarEditorUI(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>>>;
            abstract(23) fn InstantiateAvatarSelectionView(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::AvatarSelectionView>>>;
            ctor fn New(identifier: crate::BeatSaber::AvatarCore::AvatarSystemIdentifier, isFallbackSystem: bool, selectableByUser: bool, selectionSortOrder: i32, supportedOptionalAvatarDataTypes: __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<u32>>);
            inst fn RaiseAvatarDidChangeEvent();
            abstract(27) fn __GetRandomizedMultiplayerAvatarsData() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::MultiplayerAvatarData>>;
            inst fn _ctor(identifier: crate::BeatSaber::AvatarCore::AvatarSystemIdentifier, isFallbackSystem: bool, selectableByUser: bool, selectionSortOrder: i32, supportedOptionalAvatarDataTypes: __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<u32>>) = ".ctor";
            inst fn add_avatarDidChangeEvent(value: __il::Gc<crate::System::Action>);
            abstract(20) fn get_avatarCreated() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn get_isFallbackSystem() -> bool;
            inst fn get_selectableByUser() -> bool;
            inst fn get_selectionSortOrder() -> i32;
            inst fn get_supportedOptionalAvatarDataTypes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<u32>>;
            inst fn get_typeIdentifier() -> crate::BeatSaber::AvatarCore::AvatarSystemIdentifier;
            inst fn remove_avatarDidChangeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
