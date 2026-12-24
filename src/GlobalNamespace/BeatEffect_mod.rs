use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatEffect")]
cordl_type! {
    #[il2cpp("", "BeatEffect", feature = "BeatEffect")]
    class BeatEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _spriteRenderer: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _spriteTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _tubeBloomPrePassLight: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _lightIntensityCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _spriteXScaleCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _spriteYScaleCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _transparencyCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _didFinishEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::IBeatEffectDidFinishEvent>>>,
            pub _animationDuration: f32,
            pub _elapsedTime: f32,
            pub _color: crate::UnityEngine::Color,
        }
        types {
            #[cfg(feature = "BeatEffect+Pool")]
            pub Pool = crate::GlobalNamespace::BeatEffect_Pool;
        }
        methods {
            inst fn Init(color: crate::UnityEngine::Color, animationDuration: f32, rotation: crate::UnityEngine::Quaternion);
            inst fn ManualUpdate(deltaTime: f32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_didFinishEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::IBeatEffectDidFinishEvent>>>;
        }
    }
}
#[cfg(feature = "cordl_class_BeatEffect+Pool")]
cordl_type! {
    #[il2cpp("", "BeatEffect/Pool", feature = "BeatEffect+Pool")]
    class BeatEffect_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::BeatEffect>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
