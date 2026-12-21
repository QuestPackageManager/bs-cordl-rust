use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ContextCallback_1")]
cordl_type! {
    #[il2cpp("System.Threading", "ContextCallback`1", feature = "System+Threading+ContextCallback_1")]
    class ContextCallback_1<TState>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(state: __il::ByRefMut<TState>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
