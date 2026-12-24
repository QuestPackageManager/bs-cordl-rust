use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarAdapter+BeatAvatarAdapterInstallerSO")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter", "BeatAvatarAdapterInstallerSO", feature = "BeatSaber+BeatAvatarAdapter+BeatAvatarAdapterInstallerSO")]
    class BeatAvatarAdapterInstallerSO: crate::BeatSaber::AvatarCore::AbstractAdapterInstallerSO, marker = UnityObject {
        fields {
            pub _avatarPartsModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartsModelSO>,
            pub _skinColorSet: __il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSetSO>,
            pub _settings: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::BeatAvatarSystemSettings>,
            pub _beatAvatarEditorViewController: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::AvatarEditor::BeatAvatarEditorViewController>,
            pub _editAvatarColorView: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::AvatarEditor::EditAvatarColorViewController>,
        }
        methods {
            virtual(6) fn InstallBindings_0() = "InstallBindings";
            virtual(7) fn InstallBindings_DiContainer1(container: __il::Gc<crate::Zenject::DiContainer>) = "InstallBindings";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
