use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+LeaderboardStartAt")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "LeaderboardStartAt")]
    enum LeaderboardStartAt: i32 {
        CenteredOnViewer = 1i32,
        CenteredOnViewerOrTop = 2i32,
        Top = 0i32,
        Unknown = 3i32,
    }
}
