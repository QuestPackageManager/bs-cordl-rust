use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+LivestreamingAudience")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "LivestreamingAudience")]
    enum LivestreamingAudience: i32 {
        Friends = 2i32,
        OnlyMe = 3i32,
        Public = 1i32,
        Unknown = 0i32,
    }
}
