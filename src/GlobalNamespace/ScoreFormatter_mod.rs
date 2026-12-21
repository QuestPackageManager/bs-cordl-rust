use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoreFormatter")]
cordl_type! {
    #[il2cpp("", "ScoreFormatter", feature = "ScoreFormatter")]
    class ScoreFormatter: __il::Il2CppObject {
        methods {
            static fn Format(score: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
