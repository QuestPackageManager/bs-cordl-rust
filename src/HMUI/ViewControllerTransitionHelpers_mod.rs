use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ViewControllerTransitionHelpers")]
cordl_type! {
    #[il2cpp("HMUI", "ViewControllerTransitionHelpers", feature = "HMUI+ViewControllerTransitionHelpers")]
    class ViewControllerTransitionHelpers: __il::Il2CppObject {
        consts {
            kHorizontalTransitionMoveOffset: f32 = 2f32;
            kTransitionDuration: f32 = 0.4f32;
            kVerticalTransitionMoveOffset: f32 = 0.5f32;
        }
        methods {
            static fn AnimationCoroutine(transitionAnimation: __il::Gc<crate::System::Action_1<f32>>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn DoDismissTransition(toPresentViewController: __il::Gc<crate::HMUI::ViewController>, toDismissViewController: __il::Gc<crate::HMUI::ViewController>, animationDirection: crate::HMUI::ViewController_AnimationDirection, moveOffsetMultiplier: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn DoHorizontalTransition(toPresentViewController: __il::Gc<crate::HMUI::ViewController>, toDismissViewController: __il::Gc<crate::HMUI::ViewController>, moveOffsetMultiplier: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn DoPresentTransition(toPresentViewController: __il::Gc<crate::HMUI::ViewController>, toDismissViewController: __il::Gc<crate::HMUI::ViewController>, animationDirection: crate::HMUI::ViewController_AnimationDirection, moveOffsetMultiplier: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn DoVerticalTransition(toPresentViewController: __il::Gc<crate::HMUI::ViewController>, toDismissViewController: __il::Gc<crate::HMUI::ViewController>, moveOffsetMultiplier: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn ImmediateTransition(toPresentViewController: __il::Gc<crate::HMUI::ViewController>, toDismissViewController: __il::Gc<crate::HMUI::ViewController>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
