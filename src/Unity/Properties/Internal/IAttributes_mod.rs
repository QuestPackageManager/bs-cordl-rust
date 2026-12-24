use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+IAttributes")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "IAttributes", feature = "Unity+Properties+Internal+IAttributes")]
    interface IAttributes, contract = IAttributes_Methods {
        methods {
            virtual(2) fn AddAttribute(attribute: __il::Gc<crate::System::Attribute>);
            virtual(3) fn AddAttributes(attributes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>>);
            virtual(4) fn CreateAttributesScope(attributes: __il::Gc<crate::Unity::Properties::Internal::IAttributes>) -> crate::Unity::Properties::AttributesScope;
            virtual(0) fn get_Attributes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Attribute>>>;
            virtual(1) fn set_Attributes(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Attribute>>>);
        }
    }
}
