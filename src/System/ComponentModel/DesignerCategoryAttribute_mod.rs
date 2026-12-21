use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DesignerCategoryAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DesignerCategoryAttribute", feature = "System+ComponentModel+DesignerCategoryAttribute")]
    class DesignerCategoryAttribute: crate::System::Attribute {
        fields {
            pub _Category_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString1(category: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(category: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Category() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn get_TypeId() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
