use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarEditorFlowCoordinator")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarEditorFlowCoordinator", feature = "BeatSaber+AvatarCore+AvatarEditorFlowCoordinator")]
    class AvatarEditorFlowCoordinator: crate::HMUI::FlowCoordinator, contract = AvatarEditorFlowCoordinator_Methods, marker = UnityObject {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>, __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>, crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_FinishAction>>,
            pub didSetupEvent: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_EditMode>>,
            pub randomizeAllButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub _selectedAvatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>,
            pub _initialized: bool,
        }
        types {
            #[cfg(feature = "BeatSaber+AvatarCore+AvatarEditorFlowCoordinator+EditMode")]
            pub EditMode = crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_EditMode;
            #[cfg(feature = "BeatSaber+AvatarCore+AvatarEditorFlowCoordinator+FinishAction")]
            pub FinishAction = crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_FinishAction;
        }
        methods {
            inst fn Finish(finishAction: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_FinishAction);
            inst fn HandleBeatAvatarEditorRandomizeAllButtonWasPressed();
            ctor fn New();
            abstract(12) fn OneTimeInitialize();
            inst fn SetAvatarSystem(avatarSystem: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>);
            virtual(11) fn Setup(editMode: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_EditMode);
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>, __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>, crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_FinishAction>>);
            inst fn add_didSetupEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_EditMode>>);
            inst fn add_randomizeAllButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>, __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>, crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_FinishAction>>);
            inst fn remove_didSetupEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_EditMode>>);
            inst fn remove_randomizeAllButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarEditorFlowCoordinator+EditMode")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarEditorFlowCoordinator/EditMode")]
    enum AvatarEditorFlowCoordinator_EditMode: i32 {
        Create = 0i32,
        Edit = 1i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarEditorFlowCoordinator+FinishAction")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarEditorFlowCoordinator/FinishAction")]
    enum AvatarEditorFlowCoordinator_FinishAction: i32 {
        Apply = 1i32,
        Cancel = 0i32,
    }
}
