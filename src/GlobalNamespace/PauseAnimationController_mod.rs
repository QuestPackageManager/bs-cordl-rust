use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PauseAnimationController")]
cordl_type! {
    #[il2cpp("", "PauseAnimationController", feature = "PauseAnimationController")]
    class PauseAnimationController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
            pub resumeFromPauseAnimationDidFinishEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn Awake();
            inst fn EnterPauseAnimationDidFinish();
            ctor fn New();
            inst fn ResumeFromPauseAnimationDidFinish();
            inst fn StartEnterPauseAnimation();
            inst fn StartResumeFromPauseAnimation();
            inst fn _ctor() = ".ctor";
            inst fn add_resumeFromPauseAnimationDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_resumeFromPauseAnimationDidFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
