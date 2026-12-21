use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JObject")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JObject", feature = "Newtonsoft+Json+Linq+JObject")]
    class JObject: crate::Newtonsoft::Json::Linq::JContainer {
        implements {
            crate::System::Collections::Generic::ICollection_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>,
            crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>,
            crate::System::Collections::IEnumerable,
            crate::System::ComponentModel::ICustomTypeDescriptor,
            crate::System::ComponentModel::INotifyPropertyChanged,
            crate::System::ComponentModel::INotifyPropertyChanging,
        }
        fields {
            pub _properties: __il::Gc<crate::Newtonsoft::Json::Linq::JPropertyKeyedCollection>,
            pub PropertyChanged: __il::Gc<crate::System::ComponentModel::PropertyChangedEventHandler>,
            pub PropertyChanging: __il::Gc<crate::System::ComponentModel::PropertyChangingEventHandler>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Linq+JObject+JObjectDynamicProxy")]
            pub JObjectDynamicProxy = crate::Newtonsoft::Json::Linq::JObject_JObjectDynamicProxy;
            #[cfg(feature = "Newtonsoft+Json+Linq+JObject+__WriteToAsync_g__AwaitProperties_0_0_d")]
            pub __WriteToAsync_g__AwaitProperties_0_0_d = crate::Newtonsoft::Json::Linq::JObject___WriteToAsync_g__AwaitProperties_0_0_d;
        }
        methods {
            inst fn Add(propertyName: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            virtual(13) fn CloneToken(settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn ContainsKey(propertyName: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(14) fn DeepEquals(node: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            static fn FromObject_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JObject> = "FromObject";
            static fn FromObject_JsonSerializer1(o: __il::Gc<__il::Il2CppObject>, jsonSerializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JObject> = "FromObject";
            virtual(25) fn GetDeepHashCode() -> i32;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>>;
            virtual(26) fn GetMetaObject(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            inst fn GetValue_Il2CppString0(propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "GetValue";
            inst fn GetValue_StringComparison1(propertyName: __il::Gc<__il::Il2CppString>, comparison: crate::System::StringComparison) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "GetValue";
            virtual(80) fn IndexOfItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32;
            virtual(81) fn InsertItem(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, skipParentCheck: bool, copyAnnotations: bool) -> bool;
            inst fn InternalPropertyChanged(childProperty: __il::Gc<crate::Newtonsoft::Json::Linq::JProperty>);
            inst fn InternalPropertyChanging(childProperty: __il::Gc<crate::Newtonsoft::Json::Linq::JProperty>);
            static fn IsNull(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            static fn LoadAsync_CancellationToken0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JObject>>> = "LoadAsync";
            static fn LoadAsync_JsonLoadSettings_CancellationToken1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JObject>>> = "LoadAsync";
            static fn Load_JsonLoadSettings1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JObject> = "Load";
            static fn Load_JsonReader0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JObject> = "Load";
            virtual(92) fn MergeItem(content: __il::Gc<__il::Il2CppObject>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonMergeSettings>);
            ctor fn New_0();
            ctor fn New_Il2CppArray3(content: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_Il2CppObject4(content: __il::Gc<__il::Il2CppObject>);
            ctor fn New_JObject1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>);
            ctor fn New_JObject_JsonCloneSettings2(other: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>);
            virtual(125) fn OnPropertyChanged(propertyName: __il::Gc<__il::Il2CppString>);
            virtual(126) fn OnPropertyChanging(propertyName: __il::Gc<__il::Il2CppString>);
            static fn Parse_Il2CppString0(json: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JObject> = "Parse";
            static fn Parse_JsonLoadSettings1(json: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JObject> = "Parse";
            inst fn Properties() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JProperty>>>;
            inst fn PropertyValues() -> crate::Newtonsoft::Json::Linq::JEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>;
            inst fn Property_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JProperty> = "Property";
            inst fn Property_StringComparison1(name: __il::Gc<__il::Il2CppString>, comparison: crate::System::StringComparison) -> __il::Gc<crate::Newtonsoft::Json::Linq::JProperty> = "Property";
            inst fn Remove(propertyName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_Newtonsoft_Json_Linq_JToken___Add(item: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Linq::JToken>>) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,Newtonsoft.Json.Linq.JToken>>.Add";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_Newtonsoft_Json_Linq_JToken___Clear() = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,Newtonsoft.Json.Linq.JToken>>.Clear";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_Newtonsoft_Json_Linq_JToken___Contains(item: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Linq::JToken>>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,Newtonsoft.Json.Linq.JToken>>.Contains";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_Newtonsoft_Json_Linq_JToken___CopyTo(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>>, arrayIndex: i32) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,Newtonsoft.Json.Linq.JToken>>.CopyTo";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_Newtonsoft_Json_Linq_JToken___Remove(item: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Linq::JToken>>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,Newtonsoft.Json.Linq.JToken>>.Remove";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_Newtonsoft_Json_Linq_JToken___get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,Newtonsoft.Json.Linq.JToken>>.get_IsReadOnly";
            inst fn System_Collections_Generic_IDictionary_System_String_Newtonsoft_Json_Linq_JToken__get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<__il::Il2CppString>>> = "System.Collections.Generic.IDictionary<System.String,Newtonsoft.Json.Linq.JToken>.get_Keys";
            inst fn System_Collections_Generic_IDictionary_System_String_Newtonsoft_Json_Linq_JToken__get_Values() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "System.Collections.Generic.IDictionary<System.String,Newtonsoft.Json.Linq.JToken>.get_Values";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetAttributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetAttributes";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetClassName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetClassName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetComponentName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetComponentName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetConverter() -> __il::Gc<crate::System::ComponentModel::TypeConverter> = "System.ComponentModel.ICustomTypeDescriptor.GetConverter";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultEvent() -> __il::Gc<crate::System::ComponentModel::EventDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultEvent";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultProperty";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEditor(editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetEditor";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_1() -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_Il2CppArray0(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_0() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetPropertyOwner(pd: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetPropertyOwner";
            inst fn TryGetValue_ByRefMut1(propertyName: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>) -> bool = "TryGetValue";
            inst fn TryGetValue_StringComparison_ByRefMut0(propertyName: __il::Gc<__il::Il2CppString>, comparison: crate::System::StringComparison, value: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>) -> bool = "TryGetValue";
            virtual(90) fn ValidateToken(o: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, existing: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            virtual(24) fn WriteTo(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>);
            virtual(12) fn WriteToAsync(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, cancellationToken: crate::System::Threading::CancellationToken, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _WriteToAsync_g__AwaitProperties_0_0(task: __il::Gc<crate::System::Threading::Tasks::Task>, i: i32, Writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, CancellationToken: crate::System::Threading::CancellationToken, Converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<WriteToAsync>g__AwaitProperties|0_0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray3(content: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_Il2CppObject4(content: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_JObject1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>) = ".ctor";
            inst fn _ctor_JObject_JsonCloneSettings2(other: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) = ".ctor";
            inst fn add_PropertyChanged(value: __il::Gc<crate::System::ComponentModel::PropertyChangedEventHandler>);
            inst fn add_PropertyChanging(value: __il::Gc<crate::System::ComponentModel::PropertyChangingEventHandler>);
            virtual(75) fn get_ChildrenTokens() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            virtual(17) fn get_Item_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "get_Item";
            inst fn get_Item_Il2CppString1(propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "get_Item";
            virtual(15) fn get_Type() -> crate::Newtonsoft::Json::Linq::JTokenType;
            inst fn remove_PropertyChanged(value: __il::Gc<crate::System::ComponentModel::PropertyChangedEventHandler>);
            inst fn remove_PropertyChanging(value: __il::Gc<crate::System::ComponentModel::PropertyChangingEventHandler>);
            virtual(18) fn set_Item_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) = "set_Item";
            inst fn set_Item_Il2CppString1(propertyName: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) = "set_Item";
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JObject+JObjectDynamicProxy")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JObject/JObjectDynamicProxy", feature = "Newtonsoft+Json+Linq+JObject+JObjectDynamicProxy")]
    class JObject_JObjectDynamicProxy: crate::Newtonsoft::Json::Utilities::DynamicProxy_1<__il::Gc<crate::Newtonsoft::Json::Linq::JObject>> {
        methods {
            virtual(4) fn GetDynamicMemberNames(instance: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            virtual(11) fn TryGetMember(instance: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>, binder: __il::Gc<crate::System::Dynamic::GetMemberBinder>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            virtual(15) fn TrySetMember(instance: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>, binder: __il::Gc<crate::System::Dynamic::SetMemberBinder>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JObject+__WriteToAsync_g__AwaitProperties_0_0_d")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JObject/<<WriteToAsync>g__AwaitProperties|0_0>d", feature = "Newtonsoft+Json+Linq+JObject+__WriteToAsync_g__AwaitProperties_0_0_d")]
    struct JObject___WriteToAsync_g__AwaitProperties_0_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub task: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub __4__this: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>,
            pub i: i32,
            pub Writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>,
            pub CancellationToken: crate::System::Threading::CancellationToken,
            pub Converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>,
            pub __u__1: crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_ConfiguredTaskAwaiter,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
