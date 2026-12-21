use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityAction_4")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityAction`4", feature = "UnityEngine+Events+UnityAction_4")]
    class UnityAction_4<T0, T1, T2, T3>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg0: T0, arg1: T1, arg2: T2, arg3: T3);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
