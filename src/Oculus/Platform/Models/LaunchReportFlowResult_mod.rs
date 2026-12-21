use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LaunchReportFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LaunchReportFlowResult", feature = "Oculus+Platform+Models+LaunchReportFlowResult")]
    class LaunchReportFlowResult: __il::Il2CppObject {
        fields {
            pub DidCancel: bool,
            pub UserReportId: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
