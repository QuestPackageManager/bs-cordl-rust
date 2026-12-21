use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+BrowsableAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "BrowsableAttribute", feature = "System+ComponentModel+BrowsableAttribute")]
    class BrowsableAttribute: crate::System::Attribute {
        fields {
            pub _Browsable_k__BackingField: bool,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New(browsable: bool);
            inst fn _ctor(browsable: bool) = ".ctor";
            inst fn get_Browsable() -> bool;
        }
    }
}
