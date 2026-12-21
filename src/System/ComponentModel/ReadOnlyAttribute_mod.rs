use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ReadOnlyAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ReadOnlyAttribute", feature = "System+ComponentModel+ReadOnlyAttribute")]
    class ReadOnlyAttribute: crate::System::Attribute {
        fields {
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New(isReadOnly: bool);
            inst fn _ctor(isReadOnly: bool) = ".ctor";
            inst fn get_IsReadOnly() -> bool;
        }
    }
}
