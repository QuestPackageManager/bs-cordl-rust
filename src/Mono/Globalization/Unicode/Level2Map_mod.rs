use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+Level2Map")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "Level2Map", feature = "Mono+Globalization+Unicode+Level2Map")]
    class Level2Map: __il::Il2CppObject {
        fields {
            pub Source: u8,
            pub Replace: u8,
        }
        methods {
            ctor fn New(source: u8, replace: u8);
            inst fn _ctor(source: u8, replace: u8) = ".ctor";
        }
    }
}
