use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EditAvatarFlowCoordinatorHelper")]
cordl_type! {
    #[il2cpp("", "EditAvatarFlowCoordinatorHelper", feature = "EditAvatarFlowCoordinatorHelper")]
    class EditAvatarFlowCoordinatorHelper: __il::Il2CppObject {
        fields {
            pub _avatarSystemSelectionFlowCoordinator: __il::Gc<crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::FlowCoordinator>, crate::GlobalNamespace::EditAvatarFlowCoordinatorHelper_FinishAction>>,
            pub _parentFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>,
            pub _singleAvatarEditorFlowCoordinator: __il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>,
        }
        types {
            #[cfg(feature = "EditAvatarFlowCoordinatorHelper+FinishAction")]
            pub FinishAction = crate::GlobalNamespace::EditAvatarFlowCoordinatorHelper_FinishAction;
        }
        methods {
            inst fn HandleAvatarEditorFlowCoordinatorDidFinish(flowCoordinator: __il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>, avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>, finishAction: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_FinishAction);
            inst fn HandleAvatarSystemSelectionFlowCoordinatorDidFinish(flowCoordinator: __il::Gc<crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator>, finishAction: crate::GlobalNamespace::AvatarSystemSelectionFlowCoordinator_FinishAction);
            inst fn Initialize();
            ctor fn New();
            inst fn PresentAvatarEditorFlowCoordinator(flowCoordinator: __il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>, editMode: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_EditMode, parentFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>, immediately: bool, replaceTopViewController: bool);
            inst fn Show(parentFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>, backButtonVisible: bool, immediately: bool, replaceTopViewController: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::FlowCoordinator>, crate::GlobalNamespace::EditAvatarFlowCoordinatorHelper_FinishAction>>);
            inst fn get__hasOnlyOneAvatarSystem() -> bool;
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::FlowCoordinator>, crate::GlobalNamespace::EditAvatarFlowCoordinatorHelper_FinishAction>>);
        }
    }
}
#[cfg(feature = "cordl_class_EditAvatarFlowCoordinatorHelper+FinishAction")]
cordl_type! {
    #[il2cpp("", "EditAvatarFlowCoordinatorHelper/FinishAction")]
    enum EditAvatarFlowCoordinatorHelper_FinishAction: i32 {
        Back = 1i32,
        Continue = 0i32,
    }
}
