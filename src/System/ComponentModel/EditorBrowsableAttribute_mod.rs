use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+EditorBrowsableAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "EditorBrowsableAttribute", feature = "System+ComponentModel+EditorBrowsableAttribute")]
    class EditorBrowsableAttribute: crate::System::Attribute {
        fields {
            pub browsableState: crate::System::ComponentModel::EditorBrowsableState,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(state: crate::System::ComponentModel::EditorBrowsableState);
            inst fn _ctor(state: crate::System::ComponentModel::EditorBrowsableState) = ".ctor";
        }
    }
}
