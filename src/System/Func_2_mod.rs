use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Func_2")]
cordl_type! {
    #[il2cpp("System", "Func`2", feature = "System+Func_2")]
    class Func_2<T, TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg: T) -> TResult;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
