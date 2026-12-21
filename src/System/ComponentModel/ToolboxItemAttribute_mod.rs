use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ToolboxItemAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ToolboxItemAttribute", feature = "System+ComponentModel+ToolboxItemAttribute")]
    class ToolboxItemAttribute: crate::System::Attribute {
        fields {
            pub _toolboxItemTypeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New_Il2CppString1(toolboxItemTypeName: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool0(defaultType: bool);
            inst fn _ctor_Il2CppString1(toolboxItemTypeName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool0(defaultType: bool) = ".ctor";
            inst fn get_ToolboxItemTypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
