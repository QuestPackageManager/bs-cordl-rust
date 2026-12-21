use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MultiplayerErrorOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MultiplayerErrorOptions", feature = "Oculus+Platform+MultiplayerErrorOptions")]
    class MultiplayerErrorOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetErrorKey(value: crate::Oculus::Platform::MultiplayerErrorErrorKey);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::MultiplayerErrorOptions>) -> crate::System::IntPtr;
        }
    }
}
