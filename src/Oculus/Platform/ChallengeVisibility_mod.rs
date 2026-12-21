use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+ChallengeVisibility")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "ChallengeVisibility")]
    enum ChallengeVisibility: i32 {
        InviteOnly = 1i32,
        Private = 3i32,
        Public = 2i32,
        Unknown = 0i32,
    }
}
