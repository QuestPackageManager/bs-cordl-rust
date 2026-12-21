use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonConverterAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonConverterAttribute", feature = "Newtonsoft+Json+JsonConverterAttribute")]
    class JsonConverterAttribute: crate::System::Attribute {
        fields {
            pub _converterType: __il::Gc<crate::System::Type>,
            pub _ConverterParameters_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            ctor fn New_Il2CppArray1(converterType: __il::Gc<crate::System::Type>, converterParameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_Type0(converterType: __il::Gc<crate::System::Type>);
            inst fn _ctor_Il2CppArray1(converterType: __il::Gc<crate::System::Type>, converterParameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_Type0(converterType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_ConverterParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ConverterType() -> __il::Gc<crate::System::Type>;
        }
    }
}
