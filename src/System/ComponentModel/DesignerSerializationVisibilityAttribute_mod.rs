use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DesignerSerializationVisibilityAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DesignerSerializationVisibilityAttribute", feature = "System+ComponentModel+DesignerSerializationVisibilityAttribute")]
    class DesignerSerializationVisibilityAttribute: crate::System::Attribute {
        fields {
            pub _Visibility_k__BackingField: crate::System::ComponentModel::DesignerSerializationVisibility,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New(visibility: crate::System::ComponentModel::DesignerSerializationVisibility);
            inst fn _ctor(visibility: crate::System::ComponentModel::DesignerSerializationVisibility) = ".ctor";
            inst fn get_Visibility() -> crate::System::ComponentModel::DesignerSerializationVisibility;
        }
    }
}
