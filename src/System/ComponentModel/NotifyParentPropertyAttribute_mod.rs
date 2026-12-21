use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+NotifyParentPropertyAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "NotifyParentPropertyAttribute", feature = "System+ComponentModel+NotifyParentPropertyAttribute")]
    class NotifyParentPropertyAttribute: crate::System::Attribute {
        fields {
            pub notifyParent: bool,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New(notifyParent: bool);
            inst fn _ctor(notifyParent: bool) = ".ctor";
            inst fn get_NotifyParent() -> bool;
        }
    }
}
