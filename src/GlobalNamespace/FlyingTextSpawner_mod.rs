use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlyingTextSpawner")]
cordl_type! {
    #[il2cpp("", "FlyingTextSpawner", feature = "FlyingTextSpawner")]
    class FlyingTextSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IFlyingObjectEffectDidFinishEvent,
        }
        fields {
            pub _duration: f32,
            pub _xSpread: f32,
            pub _targetYPos: f32,
            pub _targetZPos: f32,
            pub _color: crate::UnityEngine::Color,
            pub _fontSize: f32,
            pub _shake: bool,
            pub _flyingTextEffectPool: __il::Gc<crate::GlobalNamespace::FlyingTextEffect_Pool>,
        }
        methods {
            inst fn HandleFlyingObjectEffectDidFinish(flyingObjectEffect: __il::Gc<crate::GlobalNamespace::FlyingObjectEffect>);
            ctor fn New();
            inst fn SpawnText(pos: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, inverseRotation: crate::UnityEngine::Quaternion, text: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
