use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarController")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarController", feature = "BeatSaber+AvatarCore+AvatarController")]
    class AvatarController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _parentingTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>,
            pub _avatarDisplayContext: crate::BeatSaber::AvatarCore::AvatarDisplayContext,
            pub _visualDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarVisualDataProvider>,
            pub _poseDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarPoseDataProvider>,
            pub _optionalDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider>,
            pub _avatar: __il::Gc<crate::BeatSaber::AvatarCore::Avatar>,
            pub _avatarLoadingTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::AvatarCore::Avatar>>>,
            pub _loadedAvatarSystemHash: u32,
        }
        methods {
            inst fn DisplayAvatar(avatar: __il::Gc<crate::BeatSaber::AvatarCore::Avatar>, avatarSystemHash: u32);
            inst fn HandleVisualDataDidChange(visualData: crate::GlobalNamespace::MultiplayerAvatarsData);
            inst fn LoadAndDisplayAvatar();
            ctor fn New();
            inst fn OnDestroy();
            inst fn ResolveAvatarSystemHash() -> u32;
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_avatar() -> __il::Gc<crate::BeatSaber::AvatarCore::Avatar>;
        }
    }
}
