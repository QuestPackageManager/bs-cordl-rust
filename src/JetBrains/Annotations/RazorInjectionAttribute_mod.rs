use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+RazorInjectionAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "RazorInjectionAttribute", feature = "JetBrains+Annotations+RazorInjectionAttribute")]
    class RazorInjectionAttribute: crate::System::Attribute {
        fields {
            pub _Type_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _FieldName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<__il::Il2CppString>, fieldName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(_cordl_type: __il::Gc<__il::Il2CppString>, fieldName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_FieldName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Type() -> __il::Gc<__il::Il2CppString>;
            inst fn set_FieldName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Type(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
