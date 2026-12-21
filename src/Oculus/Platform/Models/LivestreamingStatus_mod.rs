use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LivestreamingStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LivestreamingStatus", feature = "Oculus+Platform+Models+LivestreamingStatus")]
    class LivestreamingStatus: __il::Il2CppObject {
        fields {
            pub CommentsVisible: bool,
            pub IsPaused: bool,
            pub LivestreamingEnabled: bool,
            pub LivestreamingType: i32,
            pub MicEnabled: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
