use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Func_6")]
cordl_type! {
    #[il2cpp("System", "Func`6", feature = "System+Func_6")]
    class Func_6<T1, T2, T3, T4, T5, TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5) -> TResult;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
