use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ContainerViewController")]
cordl_type! {
    #[il2cpp("HMUI", "ContainerViewController", feature = "HMUI+ContainerViewController")]
    class ContainerViewController: crate::HMUI::ViewController, contract = ContainerViewController_Methods, marker = UnityObject {
        fields {
            pub _controllersContainer: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _viewControllers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::ViewController>>>,
        }
        methods {
            inst fn AddViewController(viewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, animationLayouter: __il::Gc<crate::System::Action_2<f32, __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ViewController>>>>>, immediately: bool);
            inst fn AddViewControllerCoroutine(newViewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, animationLayouter: __il::Gc<crate::System::Action_2<f32, __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ViewController>>>>>, immediately: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ClearChildViewControllers();
            virtual(11) fn DeactivateGameObject();
            inst fn GetNewXPositionsForViewControllers(viewControllers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::ViewController>>>, exludeFromEndCount: i32) -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn IsChildInTransition() -> bool;
            abstract(12) fn LayoutViewControllers(viewControllers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::ViewController>>>);
            ctor fn New();
            inst fn RemoveViewControllers(viewControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ViewController>>>, finishedCallback: __il::Gc<crate::System::Action>, animationLayouter: __il::Gc<crate::System::Action_3<f32, __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ViewController>>>, __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::HMUI::ViewController>>>>>, immediately: bool);
            inst fn RemoveViewControllersCoroutine(viewControllersToRemove: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ViewController>>>, finishedCallback: __il::Gc<crate::System::Action>, animationLayouter: __il::Gc<crate::System::Action_3<f32, __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ViewController>>>, __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::HMUI::ViewController>>>>>, immediately: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn SetChildViewController(viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn SetChildViewControllers(viewControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ViewController>>>);
            virtual(9) fn __Activate(addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(10) fn __Deactivate(removedFromHierarchy: bool, deactivateGameObject: bool, screenSystemDisabling: bool);
            virtual(7) fn __Init(screen: __il::Gc<crate::HMUI::Screen>, parentViewController: __il::Gc<crate::HMUI::ViewController>, containerViewController: __il::Gc<crate::HMUI::ContainerViewController>);
            inst fn _ctor() = ".ctor";
            inst fn get_controllersContainer() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_viewControllers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::ViewController>>>;
        }
    }
}
