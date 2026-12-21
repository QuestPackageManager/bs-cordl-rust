use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+BlockedUserList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "BlockedUserList", feature = "Oculus+Platform+Models+BlockedUserList")]
    class BlockedUserList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::BlockedUser>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
