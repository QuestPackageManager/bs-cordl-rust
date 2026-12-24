use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+IFunctionPointer")]
cordl_type! {
    #[il2cpp("Unity.Burst", "IFunctionPointer", feature = "Unity+Burst+IFunctionPointer")]
    interface IFunctionPointer, contract = IFunctionPointer_Methods {
        methods {
            virtual(0) fn FromIntPtr(ptr: crate::System::IntPtr) -> __il::Gc<crate::Unity::Burst::IFunctionPointer>;
        }
    }
}
