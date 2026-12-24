use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSelectionView")]
cordl_type! {
    #[il2cpp("", "BeatmapSelectionView", feature = "BeatmapSelectionView")]
    class BeatmapSelectionView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _noLevelText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetBeatmap(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn _ctor() = ".ctor";
        }
    }
}
