use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+RefreshPropertiesAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "RefreshPropertiesAttribute", feature = "System+ComponentModel+RefreshPropertiesAttribute")]
    class RefreshPropertiesAttribute: crate::System::Attribute {
        fields {
            pub refresh: crate::System::ComponentModel::RefreshProperties,
        }
        methods {
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New(refresh: crate::System::ComponentModel::RefreshProperties);
            inst fn _ctor(refresh: crate::System::ComponentModel::RefreshProperties) = ".ctor";
            inst fn get_RefreshProperties() -> crate::System::ComponentModel::RefreshProperties;
        }
    }
}
