use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SetupCoroutine")]
cordl_type! {
    #[il2cpp("UnityEngine", "SetupCoroutine", feature = "UnityEngine+SetupCoroutine")]
    class SetupCoroutine: __il::Il2CppObject {
        methods {
            static fn InvokeMember(behaviour: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>, variable: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn InvokeMoveNext(enumerator: __il::Gc<crate::System::Collections::IEnumerator>, returnValueAddress: crate::System::IntPtr);
        }
    }
}
