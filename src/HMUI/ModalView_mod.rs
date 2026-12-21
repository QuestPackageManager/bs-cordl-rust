use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ModalView")]
cordl_type! {
    #[il2cpp("HMUI", "ModalView", feature = "HMUI+ModalView")]
    class ModalView: crate::HMUI::ModalViewBase {
        fields {
            pub _presentPanelAnimations: __il::Gc<crate::HMUI::PanelAnimationSO>,
            pub _dismissPanelAnimation: __il::Gc<crate::HMUI::PanelAnimationSO>,
            pub _animateParentCanvas: bool,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub blockerClickedEvent: __il::Gc<crate::System::Action>,
            pub _previousParent: __il::Gc<crate::UnityEngine::Transform>,
            pub _isShown: bool,
            pub _viewIsValid: bool,
            pub _mainCanvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub _parentCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _blockerGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _test: i32,
        }
        methods {
            inst fn CreateBlocker() -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn GetModalRootTransform(transform: __il::Gc<crate::UnityEngine::Transform>, canvas: __il::ByRefMut<__il::Gc<crate::UnityEngine::Canvas>>, viewController: __il::ByRefMut<__il::Gc<crate::HMUI::ViewControllerBase>>) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn HandleBlockerButtonClicked();
            inst fn HandleParentViewControllerDidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            virtual(7) fn Hide(animated: bool, finishedCallback: __il::Gc<crate::System::Action>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn SetupView(screenTransform: __il::Gc<crate::UnityEngine::Transform>);
            virtual(6) fn Show(animated: bool, moveToCenter: bool, finishedCallback: __il::Gc<crate::System::Action>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn add_blockerClickedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_isShown() -> bool;
            virtual(5) fn remove_blockerClickedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
