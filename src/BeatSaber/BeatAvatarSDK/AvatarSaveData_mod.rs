use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarSaveData")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarSaveData", feature = "BeatSaber+BeatAvatarSDK+AvatarSaveData")]
    class AvatarSaveData: __il::Il2CppObject {
        fields {
            pub origin: crate::BeatSaber::BeatAvatarSDK::AvatarOrigin,
            pub headTopId: __il::Gc<__il::Il2CppString>,
            pub glassesId: __il::Gc<__il::Il2CppString>,
            pub facialHairId: __il::Gc<__il::Il2CppString>,
            pub handsId: __il::Gc<__il::Il2CppString>,
            pub clothesId: __il::Gc<__il::Il2CppString>,
            pub skinColorId: __il::Gc<__il::Il2CppString>,
            pub mouthId: __il::Gc<__il::Il2CppString>,
            pub eyesId: __il::Gc<__il::Il2CppString>,
            pub headTopPrimaryColor: crate::UnityEngine::Color,
            pub headTopSecondaryColor: crate::UnityEngine::Color,
            pub glassesColor: crate::UnityEngine::Color,
            pub facialHairColor: crate::UnityEngine::Color,
            pub handsColor: crate::UnityEngine::Color,
            pub clothesPrimaryColor: crate::UnityEngine::Color,
            pub clothesSecondaryColor: crate::UnityEngine::Color,
            pub clothesDetailColor: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
