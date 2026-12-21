use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+UserReportID")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "UserReportID", feature = "Oculus+Platform+Models+UserReportID")]
    class UserReportID: __il::Il2CppObject {
        fields {
            pub DidCancel: bool,
            pub _cordl_ID: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
