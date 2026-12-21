use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ServiceEnvironment")]
cordl_type! {
    #[il2cpp("", "ServiceEnvironment")]
    enum ServiceEnvironment: i32 {
        Development = 4i32,
        DevelopmentA = 7i32,
        DevelopmentB = 8i32,
        GameLiftAnywhere = 12i32,
        InternalPlayTest = 2i32,
        Production = 0i32,
        ProductionA = 5i32,
        ProductionB = 6i32,
        ProductionC = 9i32,
        ProductionPlayStation = 11i32,
        ProductionQuest1 = 10i32,
        QATesting = 3i32,
        ReleaseCandidate = 1i32,
    }
}
