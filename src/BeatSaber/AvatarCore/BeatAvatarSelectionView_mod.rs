use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+BeatAvatarSelectionView")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "BeatAvatarSelectionView", feature = "BeatSaber+AvatarCore+BeatAvatarSelectionView")]
    class BeatAvatarSelectionView: crate::BeatSaber::AvatarCore::AvatarSelectionView, marker = UnityObject {
        fields {
            pub _avatarContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _beatAvatarVisualController: __il::Gc<crate::BeatSaber::BeatAvatarSDK::BeatAvatarVisualController>,
            pub _avatarTweenController: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::AvatarEditor::AvatarTweenController>,
            pub _avatarDataModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarDataModel>,
        }
        methods {
            virtual(7) fn Activate();
            virtual(8) fn Deactivate();
            inst fn HandleAvatarDataModelDidChangeAvatarData(data: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>);
            inst fn Init();
            ctor fn New();
            inst fn OnDestroy();
            virtual(6) fn SetCreated(isCreated: bool);
            inst fn UpdateAvatarVisuals();
            inst fn _ctor() = ".ctor";
        }
    }
}
