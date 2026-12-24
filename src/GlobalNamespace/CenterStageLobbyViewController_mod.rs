use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CenterStageLobbyViewController")]
cordl_type! {
    #[il2cpp("", "CenterStageLobbyViewController", feature = "CenterStageLobbyViewController")]
    class CenterStageLobbyViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _beatmapSelectionView: __il::Gc<crate::GlobalNamespace::BeatmapSelectionView>,
            pub _modifiersSelectionView: __il::Gc<crate::GlobalNamespace::ModifiersSelectionView>,
        }
        methods {
            ctor fn New();
            inst fn SetLevelGameplaySetupData(levelGameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
