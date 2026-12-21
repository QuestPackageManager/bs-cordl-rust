use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptionProviderAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptionProviderAttribute", feature = "System+ComponentModel+TypeDescriptionProviderAttribute")]
    class TypeDescriptionProviderAttribute: crate::System::Attribute {
        fields {
            pub _TypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(typeName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(typeName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
