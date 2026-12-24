use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScreenBackButtonAnimationController")]
cordl_type! {
    #[il2cpp("", "ScreenBackButtonAnimationController", feature = "ScreenBackButtonAnimationController")]
    class ScreenBackButtonAnimationController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
            pub _animationHashes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::ScreenBackButtonAnimationController_AnimationType, i32>>,
        }
        types {
            #[cfg(feature = "ScreenBackButtonAnimationController+AnimationType")]
            pub AnimationType = crate::GlobalNamespace::ScreenBackButtonAnimationController_AnimationType;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn StartAnimation(animationType: crate::GlobalNamespace::ScreenBackButtonAnimationController_AnimationType);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScreenBackButtonAnimationController+AnimationType")]
cordl_type! {
    #[il2cpp("", "ScreenBackButtonAnimationController/AnimationType")]
    enum ScreenBackButtonAnimationController_AnimationType: i32 {
        FadeIn = 0i32,
        FadeOut = 1i32,
        MoveIn = 2i32,
        MoveIn2 = 4i32,
        MoveOut = 3i32,
        MoveOut2 = 5i32,
    }
}
