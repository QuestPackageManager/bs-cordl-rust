use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectAvatarSystemCell")]
cordl_type! {
    #[il2cpp("", "SelectAvatarSystemCell", feature = "SelectAvatarSystemCell")]
    class SelectAvatarSystemCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>,
            pub didSetAvatarSystemPreferredEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>,
            pub didRequestEditOfAvatarEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>,
            pub didRequestCreationOfAvatarEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>,
            pub _loadedAvatarSystemMetadata: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>,
            pub _selectedAvatarSystemMetadata: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>,
            pub _loadedSelectionView: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSelectionView>,
            pub _activateViewOnEnable: bool,
        }
        methods {
            inst fn Activate();
            inst fn Deactivate();
            inst fn HandleLoadedSelectionViewDidPressCreateButton();
            inst fn HandleLoadedSelectionViewDidPressEditButton();
            inst fn HandleLoadedSelectionViewDidPressPreferredButton();
            inst fn Load(avatarSystemMetadata: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            ctor fn New();
            virtual(5) fn OnEnable();
            inst fn ReloadIsCreated();
            inst fn SetSelectedAvatarSystem(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn TryActivateOnEnable();
            inst fn _ctor() = ".ctor";
            inst fn add_didRequestCreationOfAvatarEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn add_didRequestEditOfAvatarEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn add_didSetAvatarSystemPreferredEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn remove_didRequestCreationOfAvatarEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn remove_didRequestEditOfAvatarEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn remove_didSetAvatarSystemPreferredEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
        }
    }
}
