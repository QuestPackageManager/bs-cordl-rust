use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ViewController")]
cordl_type! {
    #[il2cpp("HMUI", "ViewController", feature = "HMUI+ViewController")]
    class ViewController: crate::HMUI::ViewControllerBase, marker = UnityObject {
        fields {
            pub _buttonBinder_k__BackingField: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _containerViewController: __il::Gc<crate::HMUI::ContainerViewController>,
            pub _parentViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _childViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _screen: __il::Gc<crate::HMUI::Screen>,
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _canvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _wasActivatedBefore: bool,
            pub _isActivated: bool,
            pub _isInTransition: bool,
            pub _graphicRaycaster: __il::Gc<crate::UnityEngine::EventSystems::BaseRaycaster>,
        }
        consts {
            kTransitionDuration: f32 = 0.4f32;
            kTransitionMoveOffset: f32 = 2f32;
        }
        types {
            #[cfg(feature = "HMUI+ViewController+AnimationDirection")]
            pub AnimationDirection = crate::HMUI::ViewController_AnimationDirection;
            #[cfg(feature = "HMUI+ViewController+AnimationType")]
            pub AnimationType = crate::HMUI::ViewController_AnimationType;
        }
        methods {
            virtual(11) fn DeactivateGameObject();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn DismissViewControllerCoroutine(finishedCallback: __il::Gc<crate::System::Action>, animationDirection: crate::HMUI::ViewController_AnimationDirection, immediately: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn IsViewControllerInHierarchy(viewController: __il::Gc<crate::HMUI::ViewController>) -> bool;
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn PresentViewControllerCoroutine(newViewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, animationDirection: crate::HMUI::ViewController_AnimationDirection, immediately: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ReplaceViewControllerCoroutine(newViewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, animationType: crate::HMUI::ViewController_AnimationType, animationDirection: crate::HMUI::ViewController_AnimationDirection) -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(9) fn __Activate(addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(10) fn __Deactivate(removedFromHierarchy: bool, deactivateGameObject: bool, screenSystemDisabling: bool);
            inst fn __DismissViewController(finishedCallback: __il::Gc<crate::System::Action>, animationDirection: crate::HMUI::ViewController_AnimationDirection, immediately: bool);
            virtual(7) fn __Init(screen: __il::Gc<crate::HMUI::Screen>, parentViewController: __il::Gc<crate::HMUI::ViewController>, containerViewController: __il::Gc<crate::HMUI::ContainerViewController>);
            inst fn __PresentViewController(viewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, animationDirection: crate::HMUI::ViewController_AnimationDirection, immediately: bool);
            inst fn __ReplaceViewController(viewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, animationType: crate::HMUI::ViewController_AnimationType, animationDirection: crate::HMUI::ViewController_AnimationDirection);
            virtual(8) fn __ResetViewController();
            inst fn _ctor() = ".ctor";
            inst fn get_buttonBinder() -> __il::Gc<crate::HMUI::ButtonBinder>;
            inst fn get_canvasGroup() -> __il::Gc<crate::UnityEngine::CanvasGroup>;
            inst fn get_childViewController() -> __il::Gc<crate::HMUI::ViewController>;
            inst fn get_containerViewController() -> __il::Gc<crate::HMUI::ContainerViewController>;
            inst fn get_enableUserInteractions() -> bool;
            inst fn get_graphicRaycaster() -> __il::Gc<crate::UnityEngine::EventSystems::BaseRaycaster>;
            inst fn get_isActivated() -> bool;
            inst fn get_isInTransition() -> bool;
            inst fn get_isInViewControllerHierarchy() -> bool;
            inst fn get_parentViewController() -> __il::Gc<crate::HMUI::ViewController>;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_screen() -> __il::Gc<crate::HMUI::Screen>;
            inst fn get_wasActivatedBefore() -> bool;
            inst fn set_buttonBinder(value: __il::Gc<crate::HMUI::ButtonBinder>);
            inst fn set_enableUserInteractions(value: bool);
            inst fn set_isInTransition(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+ViewController+AnimationDirection")]
cordl_type! {
    #[il2cpp("HMUI", "ViewController/AnimationDirection")]
    enum ViewController_AnimationDirection: i32 {
        Horizontal = 0i32,
        Vertical = 1i32,
    }
}
#[cfg(feature = "cordl_class_HMUI+ViewController+AnimationType")]
cordl_type! {
    #[il2cpp("HMUI", "ViewController/AnimationType")]
    enum ViewController_AnimationType: i32 {
        In = 1i32,
        None = 0i32,
        Out = 2i32,
    }
}
