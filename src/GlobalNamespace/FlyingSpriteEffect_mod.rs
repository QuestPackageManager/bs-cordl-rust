use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlyingSpriteEffect")]
cordl_type! {
    #[il2cpp("", "FlyingSpriteEffect", feature = "FlyingSpriteEffect")]
    class FlyingSpriteEffect: crate::GlobalNamespace::FlyingObjectEffect, marker = UnityObject {
        fields {
            pub _spriteRenderer: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _fadeAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _color: crate::UnityEngine::Color,
        }
        types {
            #[cfg(feature = "FlyingSpriteEffect+Pool")]
            pub Pool = crate::GlobalNamespace::FlyingSpriteEffect_Pool;
        }
        methods {
            inst fn InitAndPresent(duration: f32, targetPos: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, sprite: __il::Gc<crate::UnityEngine::Sprite>, material: __il::Gc<crate::UnityEngine::Material>, color: crate::UnityEngine::Color, shake: bool);
            virtual(4) fn ManualUpdate(t: f32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FlyingSpriteEffect+Pool")]
cordl_type! {
    #[il2cpp("", "FlyingSpriteEffect/Pool", feature = "FlyingSpriteEffect+Pool")]
    class FlyingSpriteEffect_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::FlyingSpriteEffect>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
