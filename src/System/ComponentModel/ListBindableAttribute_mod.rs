use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ListBindableAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ListBindableAttribute", feature = "System+ComponentModel+ListBindableAttribute")]
    class ListBindableAttribute: crate::System::Attribute {
        fields {
            pub _isDefault: bool,
            pub _ListBindable_k__BackingField: bool,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New(listBindable: bool);
            inst fn _ctor(listBindable: bool) = ".ctor";
            inst fn get_ListBindable() -> bool;
        }
    }
}
