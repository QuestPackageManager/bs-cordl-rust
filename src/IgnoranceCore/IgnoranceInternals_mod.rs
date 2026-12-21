use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceInternals")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceInternals", feature = "IgnoranceCore+IgnoranceInternals")]
    class IgnoranceInternals: __il::Il2CppObject {
        consts {
            BindAnyAddress: &'static str = "::0";
            Scheme: &'static str = "enet";
            Version: &'static str = "1.4.0r2 (LTS)";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
