use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JProperty")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JProperty", feature = "Newtonsoft+Json+Linq+JProperty")]
    class JProperty: crate::Newtonsoft::Json::Linq::JContainer {
        fields {
            pub _content: __il::Gc<crate::Newtonsoft::Json::Linq::JProperty_JPropertyList>,
            pub _name: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Linq+JProperty+JPropertyList")]
            pub JPropertyList = crate::Newtonsoft::Json::Linq::JProperty_JPropertyList;
        }
        methods {
            virtual(86) fn ClearItems();
            virtual(13) fn CloneToken(settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            virtual(88) fn ContainsItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            virtual(14) fn DeepEquals(node: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            virtual(25) fn GetDeepHashCode() -> i32;
            virtual(84) fn GetItem(index: i32) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            virtual(80) fn IndexOfItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32;
            virtual(81) fn InsertItem(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, skipParentCheck: bool, copyAnnotations: bool) -> bool;
            static fn LoadAsync_CancellationToken0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JProperty>>> = "LoadAsync";
            static fn LoadAsync_JsonLoadSettings_CancellationToken1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JProperty>>> = "LoadAsync";
            static fn Load_JsonLoadSettings1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JProperty> = "Load";
            static fn Load_JsonReader0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JProperty> = "Load";
            virtual(92) fn MergeItem(content: __il::Gc<__il::Il2CppObject>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonMergeSettings>);
            ctor fn New_Il2CppString2(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppArray3(name: __il::Gc<__il::Il2CppString>, content: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_Il2CppString_Il2CppObject4(name: __il::Gc<__il::Il2CppString>, content: __il::Gc<__il::Il2CppObject>);
            ctor fn New_JProperty0(other: __il::Gc<crate::Newtonsoft::Json::Linq::JProperty>);
            ctor fn New_JProperty_JsonCloneSettings1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JProperty>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>);
            virtual(83) fn RemoveItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            virtual(82) fn RemoveItemAt(index: i32);
            virtual(85) fn SetItem(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            virtual(24) fn WriteTo(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>);
            virtual(12) fn WriteToAsync_JsonWriter_CancellationToken_Il2CppArray0(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, cancellationToken: crate::System::Threading::CancellationToken, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteToAsync";
            inst fn WriteToAsync_Task_JsonWriter_CancellationToken_Il2CppArray1(task: __il::Gc<crate::System::Threading::Tasks::Task>, writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, cancellationToken: crate::System::Threading::CancellationToken, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteToAsync";
            inst fn WriteValueAsync(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, cancellationToken: crate::System::Threading::CancellationToken, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor_Il2CppString2(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray3(name: __il::Gc<__il::Il2CppString>, content: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppObject4(name: __il::Gc<__il::Il2CppString>, content: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_JProperty0(other: __il::Gc<crate::Newtonsoft::Json::Linq::JProperty>) = ".ctor";
            inst fn _ctor_JProperty_JsonCloneSettings1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JProperty>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) = ".ctor";
            virtual(75) fn get_ChildrenTokens() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_Type() -> crate::Newtonsoft::Json::Linq::JTokenType;
            inst fn get_Value() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn set_Value(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JProperty+JPropertyList")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JProperty/JPropertyList", feature = "Newtonsoft+Json+Linq+JProperty+JPropertyList")]
    class JProperty_JPropertyList: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>,
        }
        methods {
            inst fn Add(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn Clear();
            inst fn Contains(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn IndexOf(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32;
            inst fn Insert(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            ctor fn New();
            inst fn Remove(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn set_Item(index: i32, value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
        }
    }
}
