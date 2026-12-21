use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+LocalizationRequiredAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "LocalizationRequiredAttribute", feature = "JetBrains+Annotations+LocalizationRequiredAttribute")]
    class LocalizationRequiredAttribute: crate::System::Attribute {
        fields {
            pub _Required_k__BackingField: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New__cordl_bool1(required: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(required: bool) = ".ctor";
            inst fn get_Required() -> bool;
            inst fn set_Required(value: bool);
        }
    }
}
