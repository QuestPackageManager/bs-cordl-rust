use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatAvatarEditorFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "BeatAvatarEditorFlowCoordinator", feature = "BeatAvatarEditorFlowCoordinator")]
    class BeatAvatarEditorFlowCoordinator: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator, marker = UnityObject {
        fields {
            pub _avatarTweenController: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::AvatarEditor::AvatarTweenController>,
            pub _avatarContainerGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _avatarVisualController: __il::Gc<crate::BeatSaber::BeatAvatarSDK::BeatAvatarVisualController>,
            pub _beatAvatarEditorViewController: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::AvatarEditor::BeatAvatarEditorViewController>,
            pub _editAvatarColorViewController: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::AvatarEditor::EditAvatarColorViewController>,
            pub _avatarDataModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarDataModel>,
            pub _parameterChangedAnimationCallbacks: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::BeatSaber::BeatAvatarSDK::AvatarPart, __il::Gc<crate::System::Action>>>,
            pub _coloredAvatarPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart,
            pub _originalColorOfColoredPart: crate::UnityEngine::Color,
        }
        methods {
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleBeatAvatarEditorViewCancelButtonWasPressed();
            inst fn HandleBeatAvatarEditorViewOkButtonWasPressed();
            inst fn HandleBeatAvatarViewControllerChangedAvatarPart(avatarPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart);
            inst fn HandleBeatAvatarViewControllerDidRequestColorChange(colorCallback: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, currentColor: crate::UnityEngine::Color, editPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart, uvSegment: i32);
            inst fn HandleEditColorViewControllerControllerDidFinish(apply: bool);
            inst fn HandleEditColorViewControllerDidChangedColor(color: crate::UnityEngine::Color);
            ctor fn New();
            virtual(12) fn OneTimeInitialize();
            virtual(11) fn Setup(editMode: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_EditMode);
            inst fn _ctor() = ".ctor";
        }
    }
}
