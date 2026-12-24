use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+StackedController")]
cordl_type! {
    #[il2cpp("HMUI", "StackedController", feature = "HMUI+StackedController")]
    class StackedController: crate::HMUI::ContainerViewController, marker = UnityObject {
        methods {
            virtual(12) fn LayoutViewControllers(viewControllers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::ViewController>>>);
            ctor fn New();
            inst fn PopViewController(finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn PopViewControllers(numberOfViewControllersToPop: i32, finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn PushViewController(viewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            static fn SetupViewControllerRect(viewController: __il::Gc<crate::HMUI::ViewController>, index: i32);
            static fn _PushViewController_g__AnimationLayouter_3_0(t: f32, viewControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ViewController>>>) = "<PushViewController>g__AnimationLayouter|3_0";
            inst fn _ctor() = ".ctor";
            inst fn get_topStackedViewController() -> __il::Gc<crate::HMUI::ViewController>;
        }
    }
}
