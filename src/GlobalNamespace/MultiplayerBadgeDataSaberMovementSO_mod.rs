use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBadgeDataSaberMovementSO")]
cordl_type! {
    #[il2cpp("", "MultiplayerBadgeDataSaberMovementSO", feature = "MultiplayerBadgeDataSaberMovementSO")]
    class MultiplayerBadgeDataSaberMovementSO: crate::GlobalNamespace::MultiplayerBadgeDataMinMaxFloatSO, marker = UnityObject {
        methods {
            virtual(5) fn GetValue(result: __il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>) -> f32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
