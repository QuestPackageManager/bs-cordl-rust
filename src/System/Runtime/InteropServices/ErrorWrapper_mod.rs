use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ErrorWrapper")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ErrorWrapper", feature = "System+Runtime+InteropServices+ErrorWrapper")]
    class ErrorWrapper: __il::Il2CppObject {
        fields {
            pub m_ErrorCode: i32,
        }
    }
}
