use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeIsolationScope")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeIsolationScope", feature = "UnityEngine+Rendering+VolumeIsolationScope")]
    struct VolumeIsolationScope, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(unused: bool) = ".ctor";
        }
    }
}
