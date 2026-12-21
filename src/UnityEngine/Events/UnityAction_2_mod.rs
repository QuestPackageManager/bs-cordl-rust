use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityAction_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityAction`2", feature = "UnityEngine+Events+UnityAction_2")]
    class UnityAction_2<T0, T1>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg0: T0, arg1: T1);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
