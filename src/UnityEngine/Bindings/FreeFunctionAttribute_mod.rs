use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+FreeFunctionAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "FreeFunctionAttribute", feature = "UnityEngine+Bindings+FreeFunctionAttribute")]
    class FreeFunctionAttribute: crate::UnityEngine::Bindings::NativeMethodAttribute {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString__cordl_bool2(name: __il::Gc<__il::Il2CppString>, isThreadSafe: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool2(name: __il::Gc<__il::Il2CppString>, isThreadSafe: bool) = ".ctor";
        }
    }
}
