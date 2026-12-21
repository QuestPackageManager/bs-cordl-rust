use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithOrgScopedID")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithOrgScopedID", feature = "Oculus+Platform+MessageWithOrgScopedID")]
    class MessageWithOrgScopedID: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::OrgScopedID>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::OrgScopedID>;
            virtual(53) fn GetOrgScopedID() -> __il::Gc<crate::Oculus::Platform::Models::OrgScopedID>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
