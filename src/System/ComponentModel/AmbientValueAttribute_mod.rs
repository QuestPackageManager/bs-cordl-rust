use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+AmbientValueAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "AmbientValueAttribute", feature = "System+ComponentModel+AmbientValueAttribute")]
    class AmbientValueAttribute: crate::System::Attribute {
        fields {
            pub _Value_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
