use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityAction")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityAction", feature = "UnityEngine+Events+UnityAction")]
    class UnityAction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
