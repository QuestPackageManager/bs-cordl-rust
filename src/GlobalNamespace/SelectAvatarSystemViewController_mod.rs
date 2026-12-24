use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectAvatarSystemViewController")]
cordl_type! {
    #[il2cpp("", "SelectAvatarSystemViewController", feature = "SelectAvatarSystemViewController")]
    class SelectAvatarSystemViewController: crate::HMUI::ViewController, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _hoverHint: __il::Gc<crate::HMUI::HoverHint>,
            pub _cellPrefab: __il::Gc<crate::GlobalNamespace::SelectAvatarSystemCell>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub didSetAvatarSystemPreferredEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>,
            pub didRequestEditOfAvatarEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>,
            pub didRequestCreationOfAvatarEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>,
            pub didPressContinueButtonEvent: __il::Gc<crate::System::Action>,
            pub _avatarSystems: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>,
            pub _selectedAvatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>,
        }
        consts {
            kCellIdentifier: &'static str = "cellPrefab";
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleLoadedSelectionViewDidPressCreateButton(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn HandleLoadedSelectionViewDidPressEditButton(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn HandleLoadedSelectionViewDidPressPreferredButton(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn Prewarm(avatarSystems: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>, selectedAvatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn ReloadContinueButtonInteractability();
            inst fn ReloadCreateEditButtonOfAvatarSystem(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn SetAllCellsActive(active: bool);
            inst fn SetSelectedAvatarSystem(selectedAvatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn _DidActivate_b__26_0() = "<DidActivate>b__26_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didPressContinueButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didRequestCreationOfAvatarEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn add_didRequestEditOfAvatarEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn add_didSetAvatarSystemPreferredEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn get_continueButtonVisible() -> bool;
            inst fn remove_didPressContinueButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didRequestCreationOfAvatarEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn remove_didRequestEditOfAvatarEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn remove_didSetAvatarSystemPreferredEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            inst fn set_continueButtonVisible(value: bool);
        }
    }
}
