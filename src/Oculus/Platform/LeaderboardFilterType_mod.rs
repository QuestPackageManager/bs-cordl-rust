use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+LeaderboardFilterType")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "LeaderboardFilterType")]
    enum LeaderboardFilterType: i32 {
        Friends = 1i32,
        None = 0i32,
        Unknown = 2i32,
        UserIds = 3i32,
    }
}
