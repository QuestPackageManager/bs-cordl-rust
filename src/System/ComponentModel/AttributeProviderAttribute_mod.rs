use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+AttributeProviderAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "AttributeProviderAttribute", feature = "System+ComponentModel+AttributeProviderAttribute")]
    class AttributeProviderAttribute: crate::System::Attribute {
        fields {
            pub _TypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _PropertyName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn get_PropertyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
