use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+AttributesScope")]
cordl_type! {
    #[il2cpp("Unity.Properties", "AttributesScope", feature = "Unity+Properties+AttributesScope")]
    struct AttributesScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Target: __il::Gc<crate::Unity::Properties::Internal::IAttributes>,
            pub m_Previous: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Attribute>>>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor_IAttributes_List_1_1(target: __il::Gc<crate::Unity::Properties::Internal::IAttributes>, attributes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            inst fn _ctor_IProperty_IProperty0(target: __il::Gc<crate::Unity::Properties::IProperty>, source: __il::Gc<crate::Unity::Properties::IProperty>) = ".ctor";
        }
    }
}
