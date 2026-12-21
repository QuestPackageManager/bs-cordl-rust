use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatCvar")]
cordl_type! {
    #[il2cpp("", "FloatCvar", feature = "FloatCvar")]
    class FloatCvar: crate::GlobalNamespace::Cvar_1<f32> {
        methods {
            static fn Init();
            ctor fn New(name: __il::Gc<__il::Il2CppString>, initialValue: f32);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, initialValue: f32) = ".ctor";
        }
    }
}
