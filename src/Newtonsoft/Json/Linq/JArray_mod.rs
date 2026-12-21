use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JArray")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JArray", feature = "Newtonsoft+Json+Linq+JArray")]
    class JArray: crate::Newtonsoft::Json::Linq::JContainer {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _values: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>,
        }
        methods {
            inst fn Add(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn Clear();
            virtual(13) fn CloneToken(settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn Contains(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, arrayIndex: i32);
            virtual(14) fn DeepEquals(node: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            static fn FromObject_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JArray> = "FromObject";
            static fn FromObject_JsonSerializer1(o: __il::Gc<__il::Il2CppObject>, jsonSerializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JArray> = "FromObject";
            virtual(25) fn GetDeepHashCode() -> i32;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn IndexOf(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32;
            virtual(80) fn IndexOfItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32;
            inst fn Insert(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            static fn LoadAsync_CancellationToken0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JArray>>> = "LoadAsync";
            static fn LoadAsync_JsonLoadSettings_CancellationToken1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JArray>>> = "LoadAsync";
            static fn Load_JsonLoadSettings1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JArray> = "Load";
            static fn Load_JsonReader0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JArray> = "Load";
            virtual(92) fn MergeItem(content: __il::Gc<__il::Il2CppObject>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonMergeSettings>);
            ctor fn New_0();
            ctor fn New_Il2CppArray3(content: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_Il2CppObject4(content: __il::Gc<__il::Il2CppObject>);
            ctor fn New_JArray1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JArray>);
            ctor fn New_JArray_JsonCloneSettings2(other: __il::Gc<crate::Newtonsoft::Json::Linq::JArray>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>);
            static fn Parse_Il2CppString0(json: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JArray> = "Parse";
            static fn Parse_JsonLoadSettings1(json: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JArray> = "Parse";
            inst fn Remove(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            inst fn RemoveAt(index: i32);
            virtual(24) fn WriteTo(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>);
            virtual(12) fn WriteToAsync(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, cancellationToken: crate::System::Threading::CancellationToken, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray3(content: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_Il2CppObject4(content: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_JArray1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JArray>) = ".ctor";
            inst fn _ctor_JArray_JsonCloneSettings2(other: __il::Gc<crate::Newtonsoft::Json::Linq::JArray>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) = ".ctor";
            virtual(75) fn get_ChildrenTokens() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn get_IsReadOnly() -> bool;
            virtual(17) fn get_Item_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "get_Item";
            inst fn get_Item_i32_1(index: i32) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "get_Item";
            virtual(15) fn get_Type() -> crate::Newtonsoft::Json::Linq::JTokenType;
            virtual(18) fn set_Item_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) = "set_Item";
            inst fn set_Item_i32_1(index: i32, value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) = "set_Item";
        }
    }
}
