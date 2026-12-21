use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DesignTimeVisibleAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DesignTimeVisibleAttribute", feature = "System+ComponentModel+DesignTimeVisibleAttribute")]
    class DesignTimeVisibleAttribute: crate::System::Attribute {
        fields {
            pub _Visible_k__BackingField: bool,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New(visible: bool);
            inst fn _ctor(visible: bool) = ".ctor";
            inst fn get_Visible() -> bool;
        }
    }
}
