use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RandomExtensions")]
cordl_type! {
    #[il2cpp("", "RandomExtensions", feature = "RandomExtensions")]
    class RandomExtensions: __il::Il2CppObject {
        methods {
            static fn GetBool(random: __il::Gc<crate::GlobalNamespace::IRandom>) -> bool;
            static fn GetRange(random: __il::Gc<crate::GlobalNamespace::IRandom>, min: f32, max: f32) -> f32;
            static fn Next(random: __il::Gc<crate::GlobalNamespace::IRandom>, maxValue: i32) -> i32;
            static fn NextDouble(random: __il::Gc<crate::GlobalNamespace::IRandom>) -> f64;
            static fn NextFloat(random: __il::Gc<crate::GlobalNamespace::IRandom>) -> f32;
        }
    }
}
