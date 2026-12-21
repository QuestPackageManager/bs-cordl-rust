use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LaunchUnblockFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LaunchUnblockFlowResult", feature = "Oculus+Platform+Models+LaunchUnblockFlowResult")]
    class LaunchUnblockFlowResult: __il::Il2CppObject {
        fields {
            pub DidCancel: bool,
            pub DidUnblock: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
