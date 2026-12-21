use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+PlatformInfo")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "PlatformInfo", feature = "Meta+XR+MultiplayerBlocks+Shared+PlatformInfo")]
    struct PlatformInfo {
        fields {
            pub IsEntitled: bool,
            pub Token: __il::Gc<__il::Il2CppString>,
            pub OculusUser: __il::Gc<crate::Oculus::Platform::Models::User>,
        }
    }
}
