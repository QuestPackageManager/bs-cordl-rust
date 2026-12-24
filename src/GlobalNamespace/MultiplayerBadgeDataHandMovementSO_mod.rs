use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBadgeDataHandMovementSO")]
cordl_type! {
    #[il2cpp("", "MultiplayerBadgeDataHandMovementSO", feature = "MultiplayerBadgeDataHandMovementSO")]
    class MultiplayerBadgeDataHandMovementSO: crate::GlobalNamespace::MultiplayerBadgeDataMinMaxFloatSO, marker = UnityObject {
        methods {
            virtual(5) fn GetValue(result: __il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>) -> f32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
