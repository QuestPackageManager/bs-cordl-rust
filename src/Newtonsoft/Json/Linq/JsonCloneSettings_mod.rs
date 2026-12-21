use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonCloneSettings")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JsonCloneSettings", feature = "Newtonsoft+Json+Linq+JsonCloneSettings")]
    class JsonCloneSettings: __il::Il2CppObject {
        fields {
            pub _CopyAnnotations_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_CopyAnnotations() -> bool;
            inst fn set_CopyAnnotations(value: bool);
        }
    }
}
