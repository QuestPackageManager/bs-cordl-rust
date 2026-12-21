use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RankModel")]
cordl_type! {
    #[il2cpp("", "RankModel", feature = "RankModel")]
    class RankModel: __il::Il2CppObject {
        types {
            #[cfg(feature = "RankModel+Rank")]
            pub Rank = crate::GlobalNamespace::RankModel_Rank;
        }
        methods {
            static fn GetRankForScore_ByRef0(score: __il::ByRef<crate::GlobalNamespace::LevelScore>) -> crate::GlobalNamespace::RankModel_Rank = "GetRankForScore";
            static fn GetRankForScore_i32_i32_i32_i32_1(multipliedScore: i32, modifiedScore: i32, maxMultipliedScore: i32, maxModifiedScore: i32) -> crate::GlobalNamespace::RankModel_Rank = "GetRankForScore";
            static fn GetRankName(rank: crate::GlobalNamespace::RankModel_Rank) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_RankModel+Rank")]
cordl_type! {
    #[il2cpp("", "RankModel/Rank")]
    enum RankModel_Rank: i32 {
        A = 4i32,
        B = 3i32,
        C = 2i32,
        D = 1i32,
        E = 0i32,
        S = 5i32,
        SS = 6i32,
        SSS = 7i32,
    }
}
