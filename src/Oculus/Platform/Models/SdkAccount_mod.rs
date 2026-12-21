use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+SdkAccount")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "SdkAccount", feature = "Oculus+Platform+Models+SdkAccount")]
    class SdkAccount: __il::Il2CppObject {
        fields {
            pub AccountType: crate::Oculus::Platform::SdkAccountType,
            pub UserId: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
