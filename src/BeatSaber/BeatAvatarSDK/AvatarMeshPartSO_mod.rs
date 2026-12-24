use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarMeshPartSO")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarMeshPartSO", feature = "BeatSaber+BeatAvatarSDK+AvatarMeshPartSO")]
    class AvatarMeshPartSO: crate::BeatSaber::BeatAvatarSDK::AvatarPartSO_1<__il::Gc<crate::UnityEngine::Mesh>>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
        }
    }
}
