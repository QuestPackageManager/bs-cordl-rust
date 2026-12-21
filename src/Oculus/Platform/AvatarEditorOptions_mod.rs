use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+AvatarEditorOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "AvatarEditorOptions", feature = "Oculus+Platform+AvatarEditorOptions")]
    class AvatarEditorOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetSourceOverride(value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::AvatarEditorOptions>) -> crate::System::IntPtr;
        }
    }
}
