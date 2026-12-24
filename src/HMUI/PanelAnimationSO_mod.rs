use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+PanelAnimationSO")]
cordl_type! {
    #[il2cpp("HMUI", "PanelAnimationSO", feature = "HMUI+PanelAnimationSO")]
    class PanelAnimationSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _duration: f32,
            pub _scaleXAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _scaleYAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _alphaAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _parentAlphaAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
        }
        methods {
            inst fn ExecuteAnimation_Action1(go: __il::Gc<crate::UnityEngine::GameObject>, finishedCallback: __il::Gc<crate::System::Action>) = "ExecuteAnimation";
            inst fn ExecuteAnimation_CanvasGroup_Action2(go: __il::Gc<crate::UnityEngine::GameObject>, parentCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>, finishedCallback: __il::Gc<crate::System::Action>) = "ExecuteAnimation";
            inst fn ExecuteAnimation_CanvasGroup__cordl_bool_Action3(go: __il::Gc<crate::UnityEngine::GameObject>, parentCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>, instant: bool, finishedCallback: __il::Gc<crate::System::Action>) = "ExecuteAnimation";
            inst fn ExecuteAnimation_GameObject0(go: __il::Gc<crate::UnityEngine::GameObject>) = "ExecuteAnimation";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
