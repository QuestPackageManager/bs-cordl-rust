use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+UnmanagedFunctionPointerAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "UnmanagedFunctionPointerAttribute", feature = "System+Runtime+InteropServices+UnmanagedFunctionPointerAttribute")]
    class UnmanagedFunctionPointerAttribute: crate::System::Attribute {
        fields {
            pub m_callingConvention: crate::System::Runtime::InteropServices::CallingConvention,
        }
        methods {
            ctor fn New(callingConvention: crate::System::Runtime::InteropServices::CallingConvention);
            inst fn _ctor(callingConvention: crate::System::Runtime::InteropServices::CallingConvention) = ".ctor";
            inst fn get_CallingConvention() -> crate::System::Runtime::InteropServices::CallingConvention;
        }
    }
}
