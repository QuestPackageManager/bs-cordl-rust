use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AvatarEditorResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AvatarEditorResult", feature = "Oculus+Platform+Models+AvatarEditorResult")]
    class AvatarEditorResult: __il::Il2CppObject {
        fields {
            pub RequestSent: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
