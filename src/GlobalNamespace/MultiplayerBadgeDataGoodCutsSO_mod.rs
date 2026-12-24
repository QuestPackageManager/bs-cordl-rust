use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBadgeDataGoodCutsSO")]
cordl_type! {
    #[il2cpp("", "MultiplayerBadgeDataGoodCutsSO", feature = "MultiplayerBadgeDataGoodCutsSO")]
    class MultiplayerBadgeDataGoodCutsSO: crate::GlobalNamespace::MultiplayerBadgeDataMinMaxIntSO, marker = UnityObject {
        methods {
            virtual(5) fn GetValue(result: __il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
