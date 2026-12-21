use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonExtensionDataAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonExtensionDataAttribute", feature = "Newtonsoft+Json+JsonExtensionDataAttribute")]
    class JsonExtensionDataAttribute: crate::System::Attribute {
        fields {
            pub _WriteData_k__BackingField: bool,
            pub _ReadData_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ReadData() -> bool;
            inst fn get_WriteData() -> bool;
            inst fn set_ReadData(value: bool);
            inst fn set_WriteData(value: bool);
        }
    }
}
