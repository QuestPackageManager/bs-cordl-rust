use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+AdvancedAbuseReportOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "AdvancedAbuseReportOptions", feature = "Oculus+Platform+AdvancedAbuseReportOptions")]
    class AdvancedAbuseReportOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            inst fn AddSuggestedUser(userID: u64);
            inst fn ClearDeveloperDefinedContext();
            inst fn ClearSuggestedUsers();
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetDeveloperDefinedContext(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn SetObjectType(value: __il::Gc<__il::Il2CppString>);
            inst fn SetReportType(value: crate::Oculus::Platform::AbuseReportType);
            inst fn SetVideoMode(value: crate::Oculus::Platform::AbuseReportVideoMode);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::AdvancedAbuseReportOptions>) -> crate::System::IntPtr;
        }
    }
}
