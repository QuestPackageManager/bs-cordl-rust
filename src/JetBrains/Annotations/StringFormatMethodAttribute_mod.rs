use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+StringFormatMethodAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "StringFormatMethodAttribute", feature = "JetBrains+Annotations+StringFormatMethodAttribute")]
    class StringFormatMethodAttribute: crate::System::Attribute {
        fields {
            pub _FormatParameterName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(formatParameterName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(formatParameterName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_FormatParameterName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_FormatParameterName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
