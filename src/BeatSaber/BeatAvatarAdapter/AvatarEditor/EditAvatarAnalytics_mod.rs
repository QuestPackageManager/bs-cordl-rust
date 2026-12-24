use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarEditor+EditAvatarAnalytics")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter.AvatarEditor", "EditAvatarAnalytics", feature = "BeatSaber+BeatAvatarAdapter+AvatarEditor+EditAvatarAnalytics")]
    class EditAvatarAnalytics: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _avatarEditorFlowCoordinator: __il::Gc<crate::GlobalNamespace::BeatAvatarEditorFlowCoordinator>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _avatarDataModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarDataModel>,
            pub _lastEditMode: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_EditMode,
        }
        methods {
            inst fn Awake();
            inst fn CreateEditAvatarEventData() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn HandleAvatarEditorFlowCoordinatorDidFinish(flowCoordinator: __il::Gc<crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator>, avatarSystemMetadata: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarSystemMetadata>, finishAction: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_FinishAction);
            inst fn HandleAvatarEditorFlowCoordinatorDidSetup(editMode: crate::BeatSaber::AvatarCore::AvatarEditorFlowCoordinator_EditMode);
            inst fn HandleAvatarEditorFlowCoordinatorRandomizeAllButtonWasPressed();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
