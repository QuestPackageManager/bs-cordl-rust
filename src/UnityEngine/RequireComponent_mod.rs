use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RequireComponent")]
cordl_type! {
    #[il2cpp("UnityEngine", "RequireComponent", feature = "UnityEngine+RequireComponent")]
    class RequireComponent: crate::System::Attribute {
        fields {
            pub m_Type0: __il::Gc<crate::System::Type>,
            pub m_Type1: __il::Gc<crate::System::Type>,
            pub m_Type2: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New_Type0(requiredComponent: __il::Gc<crate::System::Type>);
            ctor fn New_Type1(requiredComponent: __il::Gc<crate::System::Type>, requiredComponent2: __il::Gc<crate::System::Type>);
            inst fn _ctor_Type0(requiredComponent: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_Type1(requiredComponent: __il::Gc<crate::System::Type>, requiredComponent2: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
