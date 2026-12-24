use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarPartSO_1")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarPartSO`1", feature = "BeatSaber+BeatAvatarSDK+AvatarPartSO_1")]
    class AvatarPartSO_1<T>: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        implements {
            crate::BeatSaber::BeatAvatarSDK::IAvatarPart,
        }
        fields {
            pub _id: __il::Gc<__il::Il2CppString>,
            pub _localizationKey: __il::Gc<__il::Il2CppString>,
            pub _partAsset: T,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_localizationKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_partAsset() -> T;
        }
    }
}
