use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AvatarSystemSelectionFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "AvatarSystemSelectionFlowCoordinator", feature = "AvatarSystemSelectionFlowCoordinator")]
    class AvatarSystemSelectionFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        fields {
            pub _selectAvatarSystemViewController: __il::Gc<crate::GlobalNamespace::SelectAvatarSystemViewController>,
            pub _avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator>, crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator_FinishAction>>,
            pub _avatarFlowCoordinators: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::BeatSaber::AvatarCore::AvatarSystemIdentifier, __il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>>>,
            pub _continueButtonVisible: bool,
        }
        types {
            #[cfg(feature = "AvatarSystemSelectionFlowCoordinator+FinishAction")]
            pub FinishAction = crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator_FinishAction;
        }
        methods {
            virtual(10) fn BackButtonWasPressed(topViewController: __il::Gc<crate::HMUI::ViewController>);
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleAvatarEditorFlowCoordinatorDidFinish(flowCoordinator: __il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>, avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>, finishAction: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_FinishAction);
            inst fn HandleSelectAvatarSystemViewControllerDidPressContinueButton();
            inst fn HandleSelectAvatarSystemViewControllerDidRequestCreationOfAvatar(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn HandleSelectAvatarSystemViewControllerDidRequestEditOfAvatar(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn HandleSelectAvatarSystemViewControllerDidSetAvatarSystemPreferred(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn Initialize(avatarSystemsMetadata: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>>>);
            ctor fn New();
            inst fn SetAvatarSystemPreferred(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            inst fn Setup(continueButtonVisible: bool);
            virtual(8) fn TopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn _Initialize_b__10_0(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>) -> bool = "<Initialize>b__10_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator>, crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator_FinishAction>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator>, crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator_FinishAction>>);
        }
    }
}
#[cfg(feature = "cordl_class_AvatarSystemSelectionFlowCoordinator+FinishAction")]
cordl_type! {
    #[il2cpp("", "AvatarSystemSelectionFlowCoordinator/FinishAction")]
    enum AvatarSystemSelectionFlowCoordinator_FinishAction: i32 {
        Back = 1i32,
        Continue = 0i32,
    }
}
