use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+RuntimeArgumentHandle")]
cordl_type! {
    #[il2cpp("System", "RuntimeArgumentHandle", feature = "System+RuntimeArgumentHandle")]
    struct RuntimeArgumentHandle {
        fields {
            pub args: crate::System::IntPtr,
        }
    }
}
