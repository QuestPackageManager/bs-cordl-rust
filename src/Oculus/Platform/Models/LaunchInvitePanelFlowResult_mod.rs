use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LaunchInvitePanelFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LaunchInvitePanelFlowResult", feature = "Oculus+Platform+Models+LaunchInvitePanelFlowResult")]
    class LaunchInvitePanelFlowResult: __il::Il2CppObject {
        fields {
            pub InvitedUsers: __il::Gc<crate::Oculus::Platform::Models::UserList>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
