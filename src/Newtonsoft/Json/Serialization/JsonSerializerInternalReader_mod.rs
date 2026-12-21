use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonSerializerInternalReader")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonSerializerInternalReader", feature = "Newtonsoft+Json+Serialization+JsonSerializerInternalReader")]
    class JsonSerializerInternalReader: crate::Newtonsoft::Json::Serialization::JsonSerializerInternalBase {
        types {
            #[cfg(feature = "Newtonsoft+Json+Serialization+JsonSerializerInternalReader+CreatorPropertyContext")]
            pub CreatorPropertyContext = crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader_CreatorPropertyContext;
            #[cfg(feature = "Newtonsoft+Json+Serialization+JsonSerializerInternalReader+PropertyPresence")]
            pub PropertyPresence = crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader_PropertyPresence;
        }
        methods {
            inst fn AddReference(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, id: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn CalculatePropertyDetails(property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, propertyConverter: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>, containerContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContainerContract>, containerProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, target: __il::Gc<__il::Il2CppObject>, useExistingValue: __il::ByRefMut<bool>, currentValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, propertyContract: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>>, gottenCurrentValue: __il::ByRefMut<bool>, ignoredValue: __il::ByRefMut<bool>) -> bool;
            inst fn CheckPropertyName(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, memberName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn CoerceEmptyStringToNull(objectType: __il::Gc<crate::System::Type>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, s: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CreateDynamic(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonDynamicContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateISerializable(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonISerializableContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateISerializableItem(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, _cordl_type: __il::Gc<crate::System::Type>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonISerializableContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateJObject(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn CreateJToken(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn CreateList(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, existingValue: __il::Gc<__il::Il2CppObject>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateNewDictionary(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonDictionaryContract>, createdFromNonDefaultCreator: __il::ByRefMut<bool>) -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn CreateNewList(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonArrayContract>, createdFromNonDefaultCreator: __il::ByRefMut<bool>) -> __il::Gc<crate::System::Collections::IList>;
            inst fn CreateNewObject(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, containerMember: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, containerProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, id: __il::Gc<__il::Il2CppString>, createdFromNonDefaultCreator: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateObject(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, containerContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContainerContract>, containerMember: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, existingValue: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateObjectUsingCreatorWithParameters(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, containerProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, creator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateValueInternal(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, containerContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContainerContract>, containerMember: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, existingValue: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn Deserialize(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, checkAdditionalContent: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn DeserializeConvertable(converter: __il::Gc<crate::Newtonsoft::Json::JsonConverter>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn EndProcessProperty(newObject: __il::Gc<__il::Il2CppObject>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, initialDepth: i32, property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, presence: crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader_PropertyPresence, setDefaultValue: bool);
            inst fn EnsureArrayContract(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonArrayContract>;
            inst fn EnsureType(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, value: __il::Gc<__il::Il2CppObject>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetContract(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
            inst fn GetContractSafe(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
            inst fn GetConverter(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, memberConverter: __il::Gc<crate::Newtonsoft::Json::JsonConverter>, containerContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContainerContract>, containerProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>) -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            inst fn GetExpectedDescription(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetInternalSerializer() -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerProxy>;
            inst fn HandleError(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, readPastError: bool, initialDepth: i32);
            inst fn HasFlag(value: crate::Newtonsoft::Json::DefaultValueHandling, flag: crate::Newtonsoft::Json::DefaultValueHandling) -> bool;
            inst fn HasNoDefinedType(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>) -> bool;
            ctor fn New(serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn OnDeserialized(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, value: __il::Gc<__il::Il2CppObject>);
            inst fn OnDeserializing(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, value: __il::Gc<__il::Il2CppObject>);
            inst fn Populate(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, target: __il::Gc<__il::Il2CppObject>);
            inst fn PopulateDictionary(dictionary: __il::Gc<crate::System::Collections::IDictionary>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonDictionaryContract>, containerProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn PopulateList(list: __il::Gc<crate::System::Collections::IList>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonArrayContract>, containerProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn PopulateMultidimensionalArray(list: __il::Gc<crate::System::Collections::IList>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonArrayContract>, containerProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn PopulateObject(newObject: __il::Gc<__il::Il2CppObject>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadExtensionDataValue(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadMetadataProperties(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::ByRefMut<__il::Gc<crate::System::Type>>, contract: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, containerContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContainerContract>, containerMember: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, existingValue: __il::Gc<__il::Il2CppObject>, newValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, id: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn ReadMetadataPropertiesToken(reader: __il::Gc<crate::Newtonsoft::Json::Linq::JTokenReader>, objectType: __il::ByRefMut<__il::Gc<crate::System::Type>>, contract: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, containerContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContainerContract>, containerMember: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, existingValue: __il::Gc<__il::Il2CppObject>, newValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, id: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn ResolvePropertyAndCreatorValues(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, containerProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader_CreatorPropertyContext>>>;
            inst fn ResolveTypeName(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::ByRefMut<__il::Gc<crate::System::Type>>, contract: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, containerContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContainerContract>, containerMember: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, qualifiedTypeName: __il::Gc<__il::Il2CppString>);
            inst fn SetExtensionData(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, memberName: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>);
            inst fn SetPropertyPresence(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, requiredProperties: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader_PropertyPresence>>);
            inst fn SetPropertyValue(property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, propertyConverter: __il::Gc<crate::Newtonsoft::Json::JsonConverter>, containerContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContainerContract>, containerProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, target: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn ShouldDeserialize(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, target: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn ShouldSetPropertyValue(property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn ThrowUnexpectedEndException(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, currentObject: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Newtonsoft+Json+Serialization+JsonSerializerInternalReader+CreatorPropertyContext"
)]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonSerializerInternalReader/CreatorPropertyContext", feature = "Newtonsoft+Json+Serialization+JsonSerializerInternalReader+CreatorPropertyContext")]
    class JsonSerializerInternalReader_CreatorPropertyContext: __il::Il2CppObject {
        fields {
            pub Name: __il::Gc<__il::Il2CppString>,
            pub Property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>,
            pub ConstructorProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>,
            pub Presence: crate::System::Nullable_1<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader_PropertyPresence>,
            pub Value: __il::Gc<__il::Il2CppObject>,
            pub Used: bool,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Newtonsoft+Json+Serialization+JsonSerializerInternalReader+PropertyPresence"
)]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonSerializerInternalReader/PropertyPresence")]
    enum JsonSerializerInternalReader_PropertyPresence: i32 {
        None = 0i32,
        Null = 1i32,
        Value = 2i32,
    }
}
