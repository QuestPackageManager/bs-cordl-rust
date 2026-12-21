use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AnimationPreviewUpdateCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AnimationPreviewUpdateCallback", feature = "UnityEngine+Timeline+AnimationPreviewUpdateCallback")]
    class AnimationPreviewUpdateCallback: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineEvaluateCallback,
        }
        fields {
            pub m_Output: crate::UnityEngine::Animations::AnimationPlayableOutput,
            pub m_Graph: crate::UnityEngine::Playables::PlayableGraph,
            pub m_PreviewComponents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Animations::IAnimationWindowPreview>>>,
        }
        methods {
            inst fn Evaluate();
            inst fn FetchPreviewComponents();
            ctor fn New(output: crate::UnityEngine::Animations::AnimationPlayableOutput);
            inst fn _ctor(output: crate::UnityEngine::Animations::AnimationPlayableOutput) = ".ctor";
        }
    }
}
