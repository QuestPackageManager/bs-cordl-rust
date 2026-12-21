use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+ChallengeViewerFilter")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "ChallengeViewerFilter")]
    enum ChallengeViewerFilter: i32 {
        AllVisible = 1i32,
        Invited = 3i32,
        Participating = 2i32,
        ParticipatingOrInvited = 4i32,
        Unknown = 0i32,
    }
}
