use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResettableRandom")]
cordl_type! {
    #[il2cpp("", "ResettableRandom", feature = "ResettableRandom")]
    class ResettableRandom: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IRandom,
            crate::System::IDisposable,
        }
        fields {
            pub _determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>,
            pub _fixedSeed: i32,
            pub _random: __il::Gc<crate::System::Random>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleDeterminismSet(isDeterministic: bool);
            ctor fn New(determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>, fixedSeed: i32);
            inst fn Sample() -> f64;
            inst fn _ctor(determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>, fixedSeed: i32) = ".ctor";
        }
    }
}
