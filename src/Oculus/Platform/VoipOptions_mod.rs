use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+VoipOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "VoipOptions", feature = "Oculus+Platform+VoipOptions")]
    class VoipOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetBitrateForNewConnections(value: crate::Oculus::Platform::VoipBitrate);
            inst fn SetCreateNewConnectionUseDtx(value: crate::Oculus::Platform::VoipDtxState);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::VoipOptions>) -> crate::System::IntPtr;
        }
    }
}
