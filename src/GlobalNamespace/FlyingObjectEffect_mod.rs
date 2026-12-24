use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlyingObjectEffect")]
cordl_type! {
    #[il2cpp("", "FlyingObjectEffect", feature = "FlyingObjectEffect")]
    class FlyingObjectEffect: crate::UnityEngine::MonoBehaviour, contract = FlyingObjectEffect_Methods, marker = UnityObject {
        fields {
            pub _moveAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _shakeFrequency: f32,
            pub _shakeStrength: f32,
            pub _shakeStrengthAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _initialized: bool,
            pub _shakeRotation: crate::UnityEngine::Quaternion,
            pub _rotation: crate::UnityEngine::Quaternion,
            pub _elapsedTime: f32,
            pub _startPos: crate::UnityEngine::Vector3,
            pub _targetPos: crate::UnityEngine::Vector3,
            pub _duration: f32,
            pub _shake: bool,
            pub _didFinishEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::IFlyingObjectEffectDidFinishEvent>>>,
        }
        methods {
            inst fn InitAndPresent(duration: f32, targetPos: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, shake: bool);
            abstract(4) fn ManualUpdate(t: f32);
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_didFinishEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::IFlyingObjectEffectDidFinishEvent>>>;
        }
    }
}
