use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TestFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "TestFlowCoordinator", feature = "TestFlowCoordinator")]
    class TestFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        fields {
            pub _viewController: __il::Gc<crate::HMUI::ViewController>,
            pub _leftViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _rightViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _bottomScreenViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _topScreenViewController: __il::Gc<crate::HMUI::ViewController>,
        }
        methods {
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
