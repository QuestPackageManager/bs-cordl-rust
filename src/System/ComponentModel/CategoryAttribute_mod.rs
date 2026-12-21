use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+CategoryAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "CategoryAttribute", feature = "System+ComponentModel+CategoryAttribute")]
    class CategoryAttribute: crate::System::Attribute {
        fields {
            pub localized: bool,
            pub categoryValue: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(7) fn GetLocalizedString(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString1(category: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(category: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Category() -> __il::Gc<__il::Il2CppString>;
            static fn get_Default() -> __il::Gc<crate::System::ComponentModel::CategoryAttribute>;
        }
    }
}
