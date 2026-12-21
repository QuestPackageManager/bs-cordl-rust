use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarSystemCollection")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarSystemCollection", feature = "BeatSaber+AvatarCore+AvatarSystemCollection")]
    class AvatarSystemCollection: __il::Il2CppObject {
        fields {
            pub avatarDidChangeEvent: __il::Gc<crate::System::Action>,
            pub _availableAvatarSystems: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem>>>,
            pub _availableUserSelectableAvatarSystems: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem>>>,
            pub _supportedOptionalAvatarDataTypes: __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<u32>>,
            pub _fallbackAvatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem>,
            pub _availableAvatarSystemList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem>>>,
        }
        methods {
            static fn AvatarSystemBySelectionSortOrder(system1: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem>, system2: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem>) -> i32;
            inst fn CreateDefaultAvatarsForAvatarSystemsWithoutUserCreatedAvatarAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GetAvatarSystem_AvatarSystemIdentifier1(avatarSystemIdentifier: crate::BeatSaber::AvatarCore::AvatarSystemIdentifier) -> __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem> = "GetAvatarSystem";
            inst fn GetAvatarSystem_IAvatarSystemMetadata0(avatarSystemMetadata: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>) -> __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem> = "GetAvatarSystem";
            inst fn GetAvatarSystem_Il2CppString2(avatarTypeIdentifier: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem> = "GetAvatarSystem";
            inst fn GetAvatarSystem_u32_3(avatarTypeIdentifierHash: u32) -> __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem> = "GetAvatarSystem";
            inst fn GetMultiplayerAvatarOptionalDataProvider(selectedAvatarTypeIdentifier: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider>;
            inst fn GetMultiplayerAvatarsData(selectedAvatarTypeIdentifier: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::MultiplayerAvatarsData>>;
            inst fn HandleAvatarDidChange();
            inst fn HasAvatarSystem(avatarTypeIdentifierHash: u32) -> bool;
            ctor fn New(boundAvatarSystems: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem>>>);
            inst fn _ctor(boundAvatarSystems: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystem>>>) = ".ctor";
            inst fn add_avatarDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_anyAvatarCreated() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn get_availableAvatarSystems() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>;
            inst fn get_selectableAvatarSystems() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>;
            inst fn get_supportedOptionalAvatarDataType() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<u32>>;
            inst fn remove_avatarDidChangeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
