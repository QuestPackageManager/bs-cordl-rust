use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DisplayNameAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DisplayNameAttribute", feature = "System+ComponentModel+DisplayNameAttribute")]
    class DisplayNameAttribute: crate::System::Attribute {
        fields {
            pub _DisplayNameValue_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString1(displayName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(displayName: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(7) fn get_DisplayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DisplayNameValue() -> __il::Gc<__il::Il2CppString>;
            inst fn set_DisplayNameValue(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
