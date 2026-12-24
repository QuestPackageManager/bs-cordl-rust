use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlyingSpriteSpawner")]
cordl_type! {
    #[il2cpp("", "FlyingSpriteSpawner", feature = "FlyingSpriteSpawner")]
    class FlyingSpriteSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IFlyingObjectEffectDidFinishEvent,
        }
        fields {
            pub _sprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _material: __il::Gc<crate::UnityEngine::Material>,
            pub _duration: f32,
            pub _xSpread: f32,
            pub _targetYPos: f32,
            pub _targetZPos: f32,
            pub _color: crate::UnityEngine::Color,
            pub _shake: bool,
            pub _flyingSpriteEffectPool: __il::Gc<crate::GlobalNamespace::FlyingSpriteEffect_Pool>,
        }
        methods {
            inst fn HandleFlyingObjectEffectDidFinish(flyingObjectEffect: __il::Gc<crate::GlobalNamespace::FlyingObjectEffect>);
            ctor fn New();
            inst fn SpawnFlyingSprite(pos: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, inverseRotation: crate::UnityEngine::Quaternion);
            inst fn _ctor() = ".ctor";
        }
    }
}
