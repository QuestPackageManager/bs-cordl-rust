use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+RichPresenceOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "RichPresenceOptions", feature = "Oculus+Platform+RichPresenceOptions")]
    class RichPresenceOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::RichPresenceOptions>) -> crate::System::IntPtr;
        }
    }
}
