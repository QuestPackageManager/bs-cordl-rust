use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+LivestreamingStartStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "LivestreamingStartStatus")]
    enum LivestreamingStartStatus: i32 {
        MissingParameters = -4i32,
        NoFbConnect = -2i32,
        NoPackageSet = -1i32,
        NoSessionId = -3i32,
        Success = 1i32,
        Unknown = 0i32,
    }
}
