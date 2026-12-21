use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IntCvar")]
cordl_type! {
    #[il2cpp("", "IntCvar", feature = "IntCvar")]
    class IntCvar: crate::GlobalNamespace::Cvar_1<i32> {
        methods {
            static fn Init();
            ctor fn New(name: __il::Gc<__il::Il2CppString>, initialValue: i32);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, initialValue: i32) = ".ctor";
        }
    }
}
