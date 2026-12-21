use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+SystemVoipState")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "SystemVoipState", feature = "Oculus+Platform+Models+SystemVoipState")]
    class SystemVoipState: __il::Il2CppObject {
        fields {
            pub MicrophoneMuted: crate::Oculus::Platform::VoipMuteState,
            pub Status: crate::Oculus::Platform::SystemVoipStatus,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
