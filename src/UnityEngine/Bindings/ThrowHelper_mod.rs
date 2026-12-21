use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+ThrowHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "ThrowHelper", feature = "UnityEngine+Bindings+ThrowHelper")]
    class ThrowHelper: __il::Il2CppObject {
        methods {
            static fn ThrowArgumentNullException(obj: __il::Gc<__il::Il2CppObject>, parameterName: __il::Gc<__il::Il2CppString>);
            static fn ThrowNullReferenceException(obj: __il::Gc<__il::Il2CppObject>);
        }
    }
}
