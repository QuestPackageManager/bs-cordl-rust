use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LaunchBlockFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LaunchBlockFlowResult", feature = "Oculus+Platform+Models+LaunchBlockFlowResult")]
    class LaunchBlockFlowResult: __il::Il2CppObject {
        fields {
            pub DidBlock: bool,
            pub DidCancel: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
