use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+MicrophoneAvailabilityState")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "MicrophoneAvailabilityState", feature = "Oculus+Platform+Models+MicrophoneAvailabilityState")]
    class MicrophoneAvailabilityState: __il::Il2CppObject {
        fields {
            pub MicrophoneAvailable: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
