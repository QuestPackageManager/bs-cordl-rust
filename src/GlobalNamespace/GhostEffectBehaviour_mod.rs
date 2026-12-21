use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GhostEffectBehaviour")]
cordl_type! {
    #[il2cpp("", "GhostEffectBehaviour", feature = "GhostEffectBehaviour")]
    class GhostEffectBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub alphaCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub sizeCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub distanceCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _distanceMultiplier: crate::UnityEngine::Vector3,
            pub _useStartTransform: bool,
            pub _useEndTransform: bool,
            pub _startLocalPosition: crate::UnityEngine::Vector3,
            pub _startTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _endLocalPosition: crate::UnityEngine::Vector3,
            pub _endTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _positionEasing: crate::GlobalNamespace::EaseType,
            pub _endBehavior: crate::GlobalNamespace::GhostEffectBehaviour_EndBehavior,
            pub progress: f32,
            pub textMeshPros: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TextMeshPro>>>,
            pub _canvasGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::CanvasGroup>>>,
            pub _ghostEffectType: crate::GlobalNamespace::GhostEffectBehaviour_GhostEffectType,
            pub _ghostEffectTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _direction: crate::UnityEngine::Vector3,
            pub _finished: bool,
        }
        types {
            #[cfg(feature = "GhostEffectBehaviour+EndBehavior")]
            pub EndBehavior = crate::GlobalNamespace::GhostEffectBehaviour_EndBehavior;
            #[cfg(feature = "GhostEffectBehaviour+GhostEffectType")]
            pub GhostEffectType = crate::GlobalNamespace::GhostEffectBehaviour_GhostEffectType;
        }
        methods {
            inst fn EnableObjects(on: bool);
            ctor fn New();
            virtual(17) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GhostEffectBehaviour+EndBehavior")]
cordl_type! {
    #[il2cpp("", "GhostEffectBehaviour/EndBehavior")]
    enum GhostEffectBehaviour_EndBehavior: i32 {
        DisableAll = 0i32,
        DisableCopies = 1i32,
        Nothing = 2i32,
    }
}
#[cfg(feature = "cordl_class_GhostEffectBehaviour+GhostEffectType")]
cordl_type! {
    #[il2cpp("", "GhostEffectBehaviour/GhostEffectType")]
    enum GhostEffectBehaviour_GhostEffectType: i32 {
        Canvas = 1i32,
        TextMeshPro = 0i32,
    }
}
