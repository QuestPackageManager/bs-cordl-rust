use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+UserOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "UserOptions", feature = "Oculus+Platform+UserOptions")]
    class UserOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            inst fn AddServiceProvider(value: crate::Oculus::Platform::ServiceProvider);
            inst fn ClearServiceProviders();
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetMaxUsers(value: u32);
            inst fn SetTimeWindow(value: crate::Oculus::Platform::TimeWindow);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::UserOptions>) -> crate::System::IntPtr;
        }
    }
}
