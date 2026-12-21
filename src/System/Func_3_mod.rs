use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Func_3")]
cordl_type! {
    #[il2cpp("System", "Func`3", feature = "System+Func_3")]
    class Func_3<T1, T2, TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg1: T1, arg2: T2) -> TResult;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
