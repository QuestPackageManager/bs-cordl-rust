use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LivestreamingStartResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LivestreamingStartResult", feature = "Oculus+Platform+Models+LivestreamingStartResult")]
    class LivestreamingStartResult: __il::Il2CppObject {
        fields {
            pub StreamingResult: crate::Oculus::Platform::LivestreamingStartStatus,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
