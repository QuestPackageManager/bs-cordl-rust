use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Property_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "Property`2", feature = "Unity+Properties+Property_2")]
    class Property_2<TContainer, TValue>: __il::Il2CppObject, contract = Property_2_Methods {
        implements {
            crate::Unity::Properties::IProperty,
            crate::Unity::Properties::IPropertyAccept_1<TContainer>,
            crate::Unity::Properties::IProperty_1<TContainer>,
            crate::Unity::Properties::Internal::IAttributes,
        }
        fields {
            pub m_Attributes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Attribute>>>,
        }
        methods {
            inst fn Accept(visitor: __il::Gc<crate::Unity::Properties::IPropertyVisitor>, container: __il::ByRefMut<TContainer>);
            inst fn AddAttribute(attribute: __il::Gc<crate::System::Attribute>);
            inst fn AddAttributes(attributes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>>);
            inst fn DeclaredValueType() -> __il::Gc<crate::System::Type>;
            inst fn GetAttribute<TAttribute>() -> TAttribute;
            abstract(14) fn GetValue(container: __il::ByRefMut<TContainer>) -> TValue;
            inst fn HasAttribute<TAttribute>() -> bool;
            ctor fn New();
            abstract(15) fn SetValue(container: __il::ByRefMut<TContainer>, value: TValue);
            inst fn Unity_Properties_Internal_IAttributes_AddAttribute(attribute: __il::Gc<crate::System::Attribute>) = "Unity.Properties.Internal.IAttributes.AddAttribute";
            inst fn Unity_Properties_Internal_IAttributes_AddAttributes(attributes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>>) = "Unity.Properties.Internal.IAttributes.AddAttributes";
            inst fn Unity_Properties_Internal_IAttributes_CreateAttributesScope(attributes: __il::Gc<crate::Unity::Properties::Internal::IAttributes>) -> crate::Unity::Properties::AttributesScope = "Unity.Properties.Internal.IAttributes.CreateAttributesScope";
            inst fn Unity_Properties_Internal_IAttributes_get_Attributes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Attribute>>> = "Unity.Properties.Internal.IAttributes.get_Attributes";
            inst fn Unity_Properties_Internal_IAttributes_set_Attributes(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Attribute>>>) = "Unity.Properties.Internal.IAttributes.set_Attributes";
            inst fn _ctor() = ".ctor";
            abstract(13) fn get_IsReadOnly() -> bool;
            abstract(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
