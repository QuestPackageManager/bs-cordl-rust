use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlyingScoreEffect")]
cordl_type! {
    #[il2cpp("", "FlyingScoreEffect", feature = "FlyingScoreEffect")]
    class FlyingScoreEffect: crate::GlobalNamespace::FlyingObjectEffect, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ICutScoreBufferDidChangeReceiver,
            crate::GlobalNamespace::ICutScoreBufferDidFinishReceiver,
        }
        fields {
            pub _fadeAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _maxCutDistanceScoreIndicator: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _text: __il::Gc<crate::TMPro::TextMeshPro>,
            pub _color: crate::UnityEngine::Color,
            pub _colorAMultiplier: f32,
            pub _registeredToCallbacks: bool,
            pub _cutScoreBuffer: __il::Gc<crate::GlobalNamespace::IReadonlyCutScoreBuffer>,
        }
        consts {
            kExpectedMaxScore: i32 = 115i32;
        }
        types {
            #[cfg(feature = "FlyingScoreEffect+Pool")]
            pub Pool = crate::GlobalNamespace::FlyingScoreEffect_Pool;
        }
        methods {
            inst fn HandleCutScoreBufferDidChange(cutScoreBuffer: __il::Gc<crate::GlobalNamespace::CutScoreBuffer>);
            inst fn HandleCutScoreBufferDidFinish(cutScoreBuffer: __il::Gc<crate::GlobalNamespace::CutScoreBuffer>);
            inst fn InitAndPresent(cutScoreBuffer: __il::Gc<crate::GlobalNamespace::IReadonlyCutScoreBuffer>, duration: f32, targetPos: crate::UnityEngine::Vector3, color: crate::UnityEngine::Color);
            static fn Initialize();
            virtual(4) fn ManualUpdate(t: f32);
            ctor fn New();
            inst fn RefreshScore(score: i32, maxPossibleCutScore: i32);
            inst fn UnregisterCallbacksIfNeeded();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FlyingScoreEffect+Pool")]
cordl_type! {
    #[il2cpp("", "FlyingScoreEffect/Pool", feature = "FlyingScoreEffect+Pool")]
    class FlyingScoreEffect_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::FlyingScoreEffect>> {
        methods {
            ctor fn New();
            virtual(16) fn OnDespawned(item: __il::Gc<crate::GlobalNamespace::FlyingScoreEffect>);
            inst fn _ctor() = ".ctor";
        }
    }
}
