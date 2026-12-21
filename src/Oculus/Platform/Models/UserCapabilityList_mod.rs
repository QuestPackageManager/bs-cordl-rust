use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+UserCapabilityList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "UserCapabilityList", feature = "Oculus+Platform+Models+UserCapabilityList")]
    class UserCapabilityList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::UserCapability>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
