use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FadeInOutController")]
cordl_type! {
    #[il2cpp("", "FadeInOutController", feature = "FadeInOutController")]
    class FadeInOutController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _easeValue: __il::Gc<crate::GlobalNamespace::FloatSO>,
            pub _fadeInCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _fadeOutCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _fadeInStartDelay: f32,
            pub _defaultFadeOutDuration: f32,
            pub _defaultFadeInDuration: f32,
            pub _inTransition_k__BackingField: bool,
        }
        methods {
            inst fn Fade(fromValue: f32, toValue: f32, duration: f32, startDelay: f32, curve: __il::Gc<crate::UnityEngine::AnimationCurve>, fadeFinishedCallback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn FadeIn_0() = "FadeIn";
            inst fn FadeIn_Action2(fadeInCallback: __il::Gc<crate::System::Action>) = "FadeIn";
            inst fn FadeIn_f32_1(duration: f32) = "FadeIn";
            inst fn FadeIn_f32_Action3(duration: f32, fadeInFinishedCallback: __il::Gc<crate::System::Action>) = "FadeIn";
            inst fn FadeOutInstant();
            inst fn FadeOut_0() = "FadeOut";
            inst fn FadeOut_Action2(fadeOutCallback: __il::Gc<crate::System::Action>) = "FadeOut";
            inst fn FadeOut_f32_1(duration: f32) = "FadeOut";
            inst fn FadeOut_f32_Action3(duration: f32, fadeOutFinishedCallback: __il::Gc<crate::System::Action>) = "FadeOut";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_inTransition() -> bool;
            inst fn get_isFadedOut() -> bool;
            inst fn set_inTransition(value: bool);
        }
    }
}
