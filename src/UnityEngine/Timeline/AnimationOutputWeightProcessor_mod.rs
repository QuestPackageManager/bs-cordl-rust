use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AnimationOutputWeightProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AnimationOutputWeightProcessor", feature = "UnityEngine+Timeline+AnimationOutputWeightProcessor")]
    class AnimationOutputWeightProcessor: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineEvaluateCallback,
        }
        fields {
            pub m_Output: crate::UnityEngine::Animations::AnimationPlayableOutput,
            pub m_MotionXPlayable: crate::UnityEngine::Animations::AnimationMotionXToDeltaPlayable,
            pub m_Mixers: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Timeline::AnimationOutputWeightProcessor_WeightInfo>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+AnimationOutputWeightProcessor+WeightInfo")]
            pub WeightInfo = crate::UnityEngine::Timeline::AnimationOutputWeightProcessor_WeightInfo;
        }
        methods {
            inst fn Evaluate();
            inst fn FindMixers_0() = "FindMixers";
            inst fn FindMixers_Playable_i32_Playable1(parent: crate::UnityEngine::Playables::Playable, port: i32, node: crate::UnityEngine::Playables::Playable) = "FindMixers";
            ctor fn New(output: crate::UnityEngine::Animations::AnimationPlayableOutput);
            inst fn _ctor(output: crate::UnityEngine::Animations::AnimationPlayableOutput) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AnimationOutputWeightProcessor+WeightInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AnimationOutputWeightProcessor/WeightInfo", feature = "UnityEngine+Timeline+AnimationOutputWeightProcessor+WeightInfo")]
    struct AnimationOutputWeightProcessor_WeightInfo {
        fields {
            pub mixer: crate::UnityEngine::Playables::Playable,
            pub parentMixer: crate::UnityEngine::Playables::Playable,
            pub port: i32,
        }
    }
}
