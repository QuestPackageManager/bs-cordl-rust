use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+RejoinDialogResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "RejoinDialogResult", feature = "Oculus+Platform+Models+RejoinDialogResult")]
    class RejoinDialogResult: __il::Il2CppObject {
        fields {
            pub RejoinSelected: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
