use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Func_1")]
cordl_type! {
    #[il2cpp("System", "Func`1", feature = "System+Func_1")]
    class Func_1<TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke() -> TResult;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
