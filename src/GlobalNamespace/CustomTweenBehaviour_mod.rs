use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomTweenBehaviour")]
cordl_type! {
    #[il2cpp("", "CustomTweenBehaviour", feature = "CustomTweenBehaviour")]
    class CustomTweenBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub _transforms: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub startLocationCurrentPosition: bool,
            pub startLocalPos: crate::UnityEngine::Vector3,
            pub endLocalPos: crate::UnityEngine::Vector3,
            pub easeType: crate::GlobalNamespace::EaseType,
            pub endXRelativeToSelfRotation: bool,
            pub elementDelay: f32,
            pub _lockX: bool,
            pub _lockY: bool,
            pub _lockZ: bool,
            pub _randomizeOrder: bool,
            pub _randomizedMinDurationMultiplier: f32,
            pub _duration: f32,
            pub _perItemDuration: f32,
            pub _originalLocalPos: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _initialized: bool,
            pub _randomizedOrder: __il::Gc<__il::Il2CppArray<i32>>,
            pub _randomizedDuration: __il::Gc<__il::Il2CppArray<f32>>,
        }
        methods {
            ctor fn New();
            virtual(17) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(13) fn OnGraphStart(playable: crate::UnityEngine::Playables::Playable);
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
