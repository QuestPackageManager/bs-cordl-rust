use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+SkinColorSetSO")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "SkinColorSetSO", feature = "BeatSaber+BeatAvatarSDK+SkinColorSetSO")]
    class SkinColorSetSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _colors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_colors() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSO>>>;
        }
    }
}
