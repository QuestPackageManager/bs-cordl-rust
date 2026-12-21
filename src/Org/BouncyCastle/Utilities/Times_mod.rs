use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Times")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities", "Times", feature = "Org+BouncyCastle+Utilities+Times")]
    class Times: __il::Il2CppObject {
        methods {
            static fn NanoTime() -> i64;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
