use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BoolCvar")]
cordl_type! {
    #[il2cpp("", "BoolCvar", feature = "BoolCvar")]
    class BoolCvar: crate::GlobalNamespace::Cvar_1<bool> {
        methods {
            static fn Init();
            ctor fn New(name: __il::Gc<__il::Il2CppString>, initialValue: bool);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, initialValue: bool) = ".ctor";
        }
    }
}
