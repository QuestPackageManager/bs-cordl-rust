use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+FunctionPointer_1")]
cordl_type! {
    #[il2cpp("Unity.Burst", "FunctionPointer`1", feature = "Unity+Burst+FunctionPointer_1")]
    struct FunctionPointer_1<T> {
        implements {
            crate::Unity::Burst::IFunctionPointer,
        }
        fields {
            pub _ptr: crate::System::IntPtr,
        }
        methods {
            inst fn CheckIsCreated();
            inst fn Unity_Burst_IFunctionPointer_FromIntPtr(ptr: crate::System::IntPtr) -> __il::Gc<crate::Unity::Burst::IFunctionPointer> = "Unity.Burst.IFunctionPointer.FromIntPtr";
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_Invoke() -> T;
            inst fn get_IsCreated() -> bool;
            inst fn get_Value() -> crate::System::IntPtr;
        }
    }
}
