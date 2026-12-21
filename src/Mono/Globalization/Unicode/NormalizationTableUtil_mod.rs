use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+NormalizationTableUtil")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "NormalizationTableUtil", feature = "Mono+Globalization+Unicode+NormalizationTableUtil")]
    class NormalizationTableUtil: __il::Il2CppObject {
        methods {
            static fn MapIdx(cp: i32) -> i32;
            static fn PropIdx(cp: i32) -> i32;
        }
    }
}
