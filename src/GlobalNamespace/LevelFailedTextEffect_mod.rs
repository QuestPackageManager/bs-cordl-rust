use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelFailedTextEffect")]
cordl_type! {
    #[il2cpp("", "LevelFailedTextEffect", feature = "LevelFailedTextEffect")]
    class LevelFailedTextEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
        }
        methods {
            ctor fn New();
            inst fn ShowEffect();
            inst fn _ctor() = ".ctor";
        }
    }
}
