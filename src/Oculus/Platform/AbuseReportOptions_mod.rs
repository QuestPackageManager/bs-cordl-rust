use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+AbuseReportOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "AbuseReportOptions", feature = "Oculus+Platform+AbuseReportOptions")]
    class AbuseReportOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetPreventPeopleChooser(value: bool);
            inst fn SetReportType(value: crate::Oculus::Platform::AbuseReportType);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::AbuseReportOptions>) -> crate::System::IntPtr;
        }
    }
}
