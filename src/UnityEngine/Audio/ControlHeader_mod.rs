use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ControlHeader")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ControlHeader", feature = "UnityEngine+Audio+ControlHeader")]
    struct ControlHeader {
        fields {
            pub Handle: crate::Unity::Audio::Handle,
            pub ManagedTransport: crate::System::IntPtr,
        }
    }
}
