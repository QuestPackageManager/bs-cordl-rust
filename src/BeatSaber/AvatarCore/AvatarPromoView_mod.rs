use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarPromoView")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarPromoView", feature = "BeatSaber+AvatarCore+AvatarPromoView")]
    class AvatarPromoView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
        }
    }
}
