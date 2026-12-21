use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DescriptionAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DescriptionAttribute", feature = "System+ComponentModel+DescriptionAttribute")]
    class DescriptionAttribute: crate::System::Attribute {
        fields {
            pub _DescriptionValue_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString1(description: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(description: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(7) fn get_Description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DescriptionValue() -> __il::Gc<__il::Il2CppString>;
            inst fn set_DescriptionValue(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
