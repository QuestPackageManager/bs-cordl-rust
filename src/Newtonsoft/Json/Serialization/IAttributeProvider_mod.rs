use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+IAttributeProvider")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "IAttributeProvider", feature = "Newtonsoft+Json+Serialization+IAttributeProvider")]
    interface IAttributeProvider, contract = IAttributeProvider_Methods {
        methods {
            virtual(1) fn GetAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Attribute>>> = "GetAttributes";
            virtual(0) fn GetAttributes__cordl_bool0(inherit: bool) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Attribute>>> = "GetAttributes";
        }
    }
}
