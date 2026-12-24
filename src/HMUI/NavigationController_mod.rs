use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+NavigationController")]
cordl_type! {
    #[il2cpp("HMUI", "NavigationController", feature = "HMUI+NavigationController")]
    class NavigationController: crate::HMUI::ContainerViewController, marker = UnityObject {
        fields {
            pub _orientation: crate::HMUI::NavigationController_Orientation,
            pub _reversedStacking: bool,
            pub _alignment: crate::HMUI::NavigationController_Alignment,
            pub _edgeSize: f32,
            pub _viewControllersSeparator: f32,
        }
        types {
            #[cfg(feature = "HMUI+NavigationController+Alignment")]
            pub Alignment = crate::HMUI::NavigationController_Alignment;
            #[cfg(feature = "HMUI+NavigationController+Orientation")]
            pub Orientation = crate::HMUI::NavigationController_Orientation;
        }
        methods {
            inst fn GetNewPositionsForViewControllers(viewControllers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::ViewController>>>, fixedViewControllers: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::HMUI::ViewController>>>, fixedEndPos: f32) -> __il::Gc<__il::Il2CppArray<f32>>;
            virtual(12) fn LayoutViewControllers(viewControllers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::ViewController>>>);
            ctor fn New();
            inst fn PopViewController(finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn PopViewControllers(numberOfViewControllersToPop: i32, finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn PositionVector(pos: f32) -> crate::UnityEngine::Vector3;
            inst fn PushViewController(viewController: __il::Gc<crate::HMUI::ViewController>, finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn SetupViewControllerRect(viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+NavigationController+Alignment")]
cordl_type! {
    #[il2cpp("HMUI", "NavigationController/Alignment")]
    enum NavigationController_Alignment: i32 {
        Beginning = 0i32,
        End = 2i32,
        Middle = 1i32,
    }
}
#[cfg(feature = "cordl_class_HMUI+NavigationController+Orientation")]
cordl_type! {
    #[il2cpp("HMUI", "NavigationController/Orientation")]
    enum NavigationController_Orientation: i32 {
        Horizontal = 0i32,
        Vertical = 1i32,
    }
}
