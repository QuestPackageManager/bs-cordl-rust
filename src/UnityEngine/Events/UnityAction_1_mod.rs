use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityAction_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityAction`1", feature = "UnityEngine+Events+UnityAction_1")]
    class UnityAction_1<T0>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg0: T0);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
