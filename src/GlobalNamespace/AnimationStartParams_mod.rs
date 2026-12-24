use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AnimationStartParams")]
cordl_type! {
    #[il2cpp("", "AnimationStartParams", feature = "AnimationStartParams")]
    class AnimationStartParams: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _timeOffset: f32,
            pub _speed: f32,
            pub _animation: __il::Gc<crate::UnityEngine::Animation>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
