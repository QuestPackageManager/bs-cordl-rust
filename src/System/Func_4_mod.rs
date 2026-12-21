use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Func_4")]
cordl_type! {
    #[il2cpp("System", "Func`4", feature = "System+Func_4")]
    class Func_4<T1, T2, T3, TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg1: T1, arg2: T2, arg3: T3) -> TResult;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
