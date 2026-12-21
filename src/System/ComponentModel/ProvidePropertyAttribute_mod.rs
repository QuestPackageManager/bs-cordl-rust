use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ProvidePropertyAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ProvidePropertyAttribute", feature = "System+ComponentModel+ProvidePropertyAttribute")]
    class ProvidePropertyAttribute: crate::System::Attribute {
        fields {
            pub _PropertyName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ReceiverTypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn get_PropertyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ReceiverTypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
