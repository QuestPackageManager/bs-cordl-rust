use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+DateTimeConstantAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "DateTimeConstantAttribute", feature = "System+Runtime+CompilerServices+DateTimeConstantAttribute")]
    class DateTimeConstantAttribute: crate::System::Runtime::CompilerServices::CustomConstantAttribute {
        fields {
            pub _date: crate::System::DateTime,
        }
        methods {
            virtual(7) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
