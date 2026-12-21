use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SafeHandleAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SafeHandleAccess", feature = "UnityEngine+UIElements+SafeHandleAccess")]
    struct SafeHandleAccess {
        fields {
            pub m_Handle: crate::System::IntPtr,
        }
        methods {
            inst fn IsNull() -> bool;
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
            static fn op_Implicit(a: crate::UnityEngine::UIElements::SafeHandleAccess) -> crate::System::IntPtr;
        }
    }
}
