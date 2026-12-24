use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+TypeConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeConverter", feature = "System+ComponentModel+TypeConverter")]
    class TypeConverter: __il::Il2CppObject {
        consts {
            s_UseCompatibleTypeConverterBehavior: &'static str = "UseCompatibleTypeConverterBehavior";
        }
        types {
            #[cfg(feature = "System+ComponentModel+TypeConverter+SimplePropertyDescriptor")]
            pub SimplePropertyDescriptor = crate::System::ComponentModel::TypeConverter_SimplePropertyDescriptor;
            #[cfg(feature = "System+ComponentModel+TypeConverter+StandardValuesCollection")]
            pub StandardValuesCollection = crate::System::ComponentModel::TypeConverter_StandardValuesCollection;
        }
        methods {
            virtual(4) fn CanConvertFrom_ITypeDescriptorContext_Type1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, sourceType: __il::Gc<crate::System::Type>) -> bool = "CanConvertFrom";
            inst fn CanConvertFrom_Type0(sourceType: __il::Gc<crate::System::Type>) -> bool = "CanConvertFrom";
            virtual(5) fn CanConvertTo_ITypeDescriptorContext_Type1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, destinationType: __il::Gc<crate::System::Type>) -> bool = "CanConvertTo";
            inst fn CanConvertTo_Type0(destinationType: __il::Gc<crate::System::Type>) -> bool = "CanConvertTo";
            inst fn ConvertFromInvariantString_ITypeDescriptorContext_Il2CppString1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ConvertFromInvariantString";
            inst fn ConvertFromInvariantString_Il2CppString0(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ConvertFromInvariantString";
            inst fn ConvertFromString_ITypeDescriptorContext_CultureInfo_Il2CppString2(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ConvertFromString";
            inst fn ConvertFromString_ITypeDescriptorContext_Il2CppString1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ConvertFromString";
            inst fn ConvertFromString_Il2CppString0(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ConvertFromString";
            virtual(6) fn ConvertFrom_ITypeDescriptorContext_CultureInfo_Il2CppObject1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "ConvertFrom";
            inst fn ConvertFrom_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "ConvertFrom";
            inst fn ConvertToInvariantString_ITypeDescriptorContext_Il2CppObject1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ConvertToInvariantString";
            inst fn ConvertToInvariantString_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ConvertToInvariantString";
            inst fn ConvertToString_ITypeDescriptorContext_CultureInfo_Il2CppObject2(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ConvertToString";
            inst fn ConvertToString_ITypeDescriptorContext_Il2CppObject1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ConvertToString";
            inst fn ConvertToString_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ConvertToString";
            virtual(7) fn ConvertTo_ITypeDescriptorContext_CultureInfo_Il2CppObject_Type1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ConvertTo";
            inst fn ConvertTo_Il2CppObject_Type0(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ConvertTo";
            inst fn CreateInstance_IDictionary0(propertyValues: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            virtual(8) fn CreateInstance_ITypeDescriptorContext_IDictionary1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, propertyValues: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            inst fn GetConvertFromException(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Exception>;
            inst fn GetConvertToException(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            inst fn GetCreateInstanceSupported_0() -> bool = "GetCreateInstanceSupported";
            virtual(9) fn GetCreateInstanceSupported_ITypeDescriptorContext1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool = "GetCreateInstanceSupported";
            inst fn GetPropertiesSupported_0() -> bool = "GetPropertiesSupported";
            virtual(11) fn GetPropertiesSupported_ITypeDescriptorContext1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool = "GetPropertiesSupported";
            inst fn GetProperties_ITypeDescriptorContext_Il2CppObject1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            virtual(10) fn GetProperties_ITypeDescriptorContext_Il2CppObject_Il2CppArray2(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            inst fn GetProperties_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            inst fn GetStandardValuesExclusive_0() -> bool = "GetStandardValuesExclusive";
            virtual(13) fn GetStandardValuesExclusive_ITypeDescriptorContext1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool = "GetStandardValuesExclusive";
            inst fn GetStandardValuesSupported_0() -> bool = "GetStandardValuesSupported";
            virtual(14) fn GetStandardValuesSupported_ITypeDescriptorContext1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool = "GetStandardValuesSupported";
            inst fn GetStandardValues_0() -> __il::Gc<crate::System::Collections::ICollection> = "GetStandardValues";
            virtual(12) fn GetStandardValues_ITypeDescriptorContext1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection> = "GetStandardValues";
            virtual(15) fn IsValid_ITypeDescriptorContext_Il2CppObject1(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>) -> bool = "IsValid";
            inst fn IsValid_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> bool = "IsValid";
            ctor fn New();
            inst fn SortProperties(props: __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>, names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            inst fn _ctor() = ".ctor";
            static fn get_UseCompatibleTypeConversion() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeConverter+SimplePropertyDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeConverter/SimplePropertyDescriptor", feature = "System+ComponentModel+TypeConverter+SimplePropertyDescriptor")]
    class TypeConverter_SimplePropertyDescriptor: crate::System::ComponentModel::PropertyDescriptor, contract = TypeConverter_SimplePropertyDescriptor_Methods {
        fields {
            pub componentType: __il::Gc<crate::System::Type>,
            pub propertyType: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(17) fn CanResetValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_Il2CppArray1(componentType: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, propertyType: __il::Gc<crate::System::Type>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            ctor fn New_Type_Il2CppString_Type0(componentType: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, propertyType: __il::Gc<crate::System::Type>);
            virtual(20) fn ResetValue(component: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn ShouldSerializeValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor_Il2CppArray1(componentType: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, propertyType: __il::Gc<crate::System::Type>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            inst fn _ctor_Type_Il2CppString_Type0(componentType: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, propertyType: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_IsReadOnly() -> bool;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeConverter+StandardValuesCollection")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeConverter/StandardValuesCollection", feature = "System+ComponentModel+TypeConverter+StandardValuesCollection")]
    class TypeConverter_StandardValuesCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub values: __il::Gc<crate::System::Collections::ICollection>,
            pub valueArray: __il::Gc<crate::System::Array>,
        }
        methods {
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(values: __il::Gc<crate::System::Collections::ICollection>);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(values: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
