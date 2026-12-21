use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleRandom")]
cordl_type! {
    #[il2cpp("", "SimpleRandom", feature = "SimpleRandom")]
    class SimpleRandom: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IRandom,
        }
        fields {
            pub _random: __il::Gc<crate::System::Random>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_i32_1(seed: i32);
            inst fn Sample() -> f64;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(seed: i32) = ".ctor";
        }
    }
}
