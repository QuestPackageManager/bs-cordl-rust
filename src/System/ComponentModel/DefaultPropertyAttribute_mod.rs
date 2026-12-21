use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DefaultPropertyAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DefaultPropertyAttribute", feature = "System+ComponentModel+DefaultPropertyAttribute")]
    class DefaultPropertyAttribute: crate::System::Attribute {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
