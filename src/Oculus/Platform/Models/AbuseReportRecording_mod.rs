use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AbuseReportRecording")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AbuseReportRecording", feature = "Oculus+Platform+Models+AbuseReportRecording")]
    class AbuseReportRecording: __il::Il2CppObject {
        fields {
            pub RecordingUuid: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
