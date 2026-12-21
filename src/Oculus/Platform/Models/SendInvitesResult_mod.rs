use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+SendInvitesResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "SendInvitesResult", feature = "Oculus+Platform+Models+SendInvitesResult")]
    class SendInvitesResult: __il::Il2CppObject {
        fields {
            pub Invites: __il::Gc<crate::Oculus::Platform::Models::ApplicationInviteList>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
