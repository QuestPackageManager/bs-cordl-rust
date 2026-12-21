use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LaunchFriendRequestFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LaunchFriendRequestFlowResult", feature = "Oculus+Platform+Models+LaunchFriendRequestFlowResult")]
    class LaunchFriendRequestFlowResult: __il::Il2CppObject {
        fields {
            pub DidCancel: bool,
            pub DidSendRequest: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
