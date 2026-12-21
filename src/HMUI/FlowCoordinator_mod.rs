use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+FlowCoordinator")]
cordl_type! {
    #[il2cpp("HMUI", "FlowCoordinator", feature = "HMUI+FlowCoordinator")]
    class FlowCoordinator: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _baseInputModule: __il::Gc<crate::UnityEngine::EventSystems::BaseInputModule>,
            pub _screenSystem: __il::Gc<crate::HMUI::ScreenSystem>,
            pub _parentFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>,
            pub _childFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>,
            pub _mainScreenViewControllers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::ViewController>>>,
            pub _leftScreenViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _rightScreenViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _bottomScreenViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _topScreenViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _wasActivatedBefore: bool,
            pub _title: __il::Gc<__il::Il2CppString>,
            pub _providedMainViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _providedLeftScreenViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _providedRightScreenViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _providedBottomScreenViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _providedTopScreenViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _viewControllersWereProvided: bool,
            pub _isInDidActivatePhase: bool,
            pub _isActivated: bool,
            pub _isInTransition: bool,
            pub _showBackButton: bool,
            pub _prevEventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>,
        }
        methods {
            inst fn Activate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(10) fn BackButtonWasPressed(topViewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn CanPressBackButton() -> bool;
            inst fn Deactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn DismissChildFlowCoordinatorsRecursively(immediately: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DismissChildViewControllersRecursively(immediately: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DismissFlowCoordinator(flowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>, animationDirection: crate::HMUI::ViewController_AnimationDirection, finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn DismissViewController(viewController: __il::Gc<crate::HMUI::ViewController>, animationDirection: crate::HMUI::ViewController_AnimationDirection, finishedCallback: __il::Gc<crate::System::Action>, immediately: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn HandleScreenSystemBackButtonWasPressed();
            virtual(9) fn InitialViewControllerWasPresented();
            inst fn IsFlowCoordinatorInHierarchy(flowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>) -> bool;
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn PopViewControllerFromNavigationController(navigationController: __il::Gc<crate::HMUI::NavigationController>, finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn PopViewControllersFromNavigationController(navigationController: __il::Gc<crate::HMUI::NavigationController>, numberOfControllers: i32, finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn PresentFlowCoordinator(flowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>, finishedCallback: __il::Gc<crate::System::Action>, animationDirection: crate::HMUI::ViewController_AnimationDirection, immediately: bool, replaceTopViewController: bool);
            inst fn PresentTitle(title: __il::Gc<__il::Il2CppString>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn PresentViewController(viewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, animationDirection: crate::HMUI::ViewController_AnimationDirection, immediately: bool);
            inst fn ProvideInitialViewControllers(mainViewController: __il::Gc<crate::HMUI::ViewController>, leftScreenViewController: __il::Gc<crate::HMUI::ViewController>, rightScreenViewController: __il::Gc<crate::HMUI::ViewController>, bottomScreenViewController: __il::Gc<crate::HMUI::ViewController>, topScreenViewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn PushViewControllerToNavigationController(navigationController: __il::Gc<crate::HMUI::NavigationController>, viewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn ReplaceChildFlowCoordinator(flowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>, finishedCallback: __il::Gc<crate::System::Action>, animationDirection: crate::HMUI::ViewController_AnimationDirection, immediately: bool);
            inst fn ReplaceTopViewController_Action_ViewController_AnimationType_ViewController_AnimationDirection0(viewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, animationType: crate::HMUI::ViewController_AnimationType, animationDirection: crate::HMUI::ViewController_AnimationDirection) = "ReplaceTopViewController";
            inst fn ReplaceTopViewController_FlowCoordinator_FlowCoordinator_Action_ViewController_AnimationType_ViewController_AnimationDirection1(viewController: __il::Gc<crate::HMUI::ViewController>, originalOwnerFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>, newOwnerFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>, finishedCallback: __il::Gc<crate::System::Action>, animationType: crate::HMUI::ViewController_AnimationType, animationDirection: crate::HMUI::ViewController_AnimationDirection) = "ReplaceTopViewController";
            inst fn SetBottomScreenViewController(viewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn SetGlobalUserInteraction(value: bool);
            inst fn SetLeftScreenViewController(viewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn SetRightScreenViewController(viewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn SetTitle(value: __il::Gc<__il::Il2CppString>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn SetTopScreenViewController(viewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn SetViewControllerToNavigationController(navigationController: __il::Gc<crate::HMUI::NavigationController>, viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn SetViewControllersToNavigationController(navigationController: __il::Gc<crate::HMUI::NavigationController>, viewControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ViewController>>>);
            virtual(8) fn TopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            virtual(7) fn TransitionDidFinish();
            virtual(6) fn TransitionDidStart();
            inst fn YoungestChildFlowCoordinatorOrSelf() -> __il::Gc<crate::HMUI::FlowCoordinator>;
            inst fn __ExternalActivate();
            inst fn __ExternalDeactivate();
            inst fn __StartOnScreenSystem(screenSystem: __il::Gc<crate::HMUI::ScreenSystem>);
            inst fn _ctor() = ".ctor";
            inst fn get_childFlowCoordinator() -> __il::Gc<crate::HMUI::FlowCoordinator>;
            inst fn get_isActivated() -> bool;
            inst fn get_isInTransition() -> bool;
            inst fn get_rightScreenViewController() -> __il::Gc<crate::HMUI::ViewController>;
            inst fn get_showBackButton() -> bool;
            inst fn get_title() -> __il::Gc<__il::Il2CppString>;
            inst fn get_topViewController() -> __il::Gc<crate::HMUI::ViewController>;
            inst fn set_showBackButton(value: bool);
        }
    }
}
