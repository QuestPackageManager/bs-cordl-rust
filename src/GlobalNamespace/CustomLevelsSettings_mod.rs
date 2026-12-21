use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomLevelsSettings")]
cordl_type! {
    #[il2cpp("", "CustomLevelsSettings", feature = "CustomLevelsSettings")]
    class CustomLevelsSettings: __il::Il2CppObject {
        fields {
            pub enabled: bool,
        }
        methods {
            ctor fn New(enabled: bool);
            inst fn _ctor(enabled: bool) = ".ctor";
        }
    }
}
