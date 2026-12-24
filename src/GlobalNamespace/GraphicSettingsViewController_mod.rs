use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GraphicSettingsViewController")]
cordl_type! {
    #[il2cpp("", "GraphicSettingsViewController", feature = "GraphicSettingsViewController")]
    class GraphicSettingsViewController: crate::HMUI::ViewController, contract = GraphicSettingsViewController_Methods, marker = UnityObject {
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
