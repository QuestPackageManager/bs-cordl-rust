use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StyledUITemplates+OverridableData_1")]
cordl_type! {
    #[il2cpp("StyledUITemplates", "OverridableData`1", feature = "StyledUITemplates+OverridableData_1")]
    class OverridableData_1<T>: __il::Il2CppObject, contract = OverridableData_1_Methods {
        fields {
            pub _override: bool,
            pub _data: T,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_data() -> T;
            inst fn get_overrideEnabled() -> bool;
            inst fn set_data(value: T);
            inst fn set_overrideEnabled(value: bool);
        }
    }
}
