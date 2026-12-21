use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RankModelHelper")]
cordl_type! {
    #[il2cpp("", "RankModelHelper", feature = "RankModelHelper")]
    class RankModelHelper: __il::Il2CppObject {
        methods {
            static fn MaxRankForGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>, energy: f32) -> crate::GlobalNamespace::RankModel_Rank;
        }
    }
}
