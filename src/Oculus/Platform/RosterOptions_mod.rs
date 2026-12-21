use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+RosterOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "RosterOptions", feature = "Oculus+Platform+RosterOptions")]
    class RosterOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            inst fn AddSuggestedUser(userID: u64);
            inst fn ClearSuggestedUsers();
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::RosterOptions>) -> crate::System::IntPtr;
        }
    }
}
