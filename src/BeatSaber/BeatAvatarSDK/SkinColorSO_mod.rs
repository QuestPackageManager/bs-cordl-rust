use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+SkinColorSO")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "SkinColorSO", feature = "BeatSaber+BeatAvatarSDK+SkinColorSO")]
    class SkinColorSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _id: __il::Gc<__il::Il2CppString>,
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Color() -> crate::UnityEngine::Color;
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
