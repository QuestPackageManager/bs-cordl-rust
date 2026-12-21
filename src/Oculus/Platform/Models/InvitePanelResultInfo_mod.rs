use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+InvitePanelResultInfo")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "InvitePanelResultInfo", feature = "Oculus+Platform+Models+InvitePanelResultInfo")]
    class InvitePanelResultInfo: __il::Il2CppObject {
        fields {
            pub InvitesSent: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
