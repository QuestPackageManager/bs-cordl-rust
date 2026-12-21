use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DesignOnlyAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DesignOnlyAttribute", feature = "System+ComponentModel+DesignOnlyAttribute")]
    class DesignOnlyAttribute: crate::System::Attribute {
        fields {
            pub _IsDesignOnly_k__BackingField: bool,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New(isDesignOnly: bool);
            inst fn _ctor(isDesignOnly: bool) = ".ctor";
            inst fn get_IsDesignOnly() -> bool;
        }
    }
}
