use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarPartsModelSO")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarPartsModelSO", feature = "BeatSaber+BeatAvatarSDK+AvatarPartsModelSO")]
    class AvatarPartsModelSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _headTops: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
            pub _eyes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSpritePartSO>>>,
            pub _mouths: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSpritePartSO>>>,
            pub _glasses: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
            pub _facialHair: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
            pub _hands: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
            pub _clothes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Clothes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
            inst fn get_Eyes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSpritePartSO>>>;
            inst fn get_FacialHair() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
            inst fn get_Glasses() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
            inst fn get_Hands() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
            inst fn get_Mouths() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSpritePartSO>>>;
            inst fn get_headTops() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
        }
    }
}
