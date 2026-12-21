use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+ApplicationInviteList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "ApplicationInviteList", feature = "Oculus+Platform+Models+ApplicationInviteList")]
    class ApplicationInviteList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::ApplicationInvite>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
