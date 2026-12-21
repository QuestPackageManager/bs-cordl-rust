use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LivestreamingApplicationStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LivestreamingApplicationStatus", feature = "Oculus+Platform+Models+LivestreamingApplicationStatus")]
    class LivestreamingApplicationStatus: __il::Il2CppObject {
        fields {
            pub StreamingEnabled: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
