use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JPropertyKeyedCollection")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JPropertyKeyedCollection", feature = "Newtonsoft+Json+Linq+JPropertyKeyedCollection")]
    class JPropertyKeyedCollection: crate::System::Collections::ObjectModel::Collection_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>> {
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>,
        }
        methods {
            inst fn AddKey(key: __il::Gc<__il::Il2CppString>, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn ChangeItemKey(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, newKey: __il::Gc<__il::Il2CppString>);
            virtual(35) fn ClearItems();
            inst fn Compare(other: __il::Gc<crate::Newtonsoft::Json::Linq::JPropertyKeyedCollection>) -> bool;
            inst fn Contains(key: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn ContainsItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            inst fn EnsureDictionary();
            inst fn GetKeyForItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Gc<__il::Il2CppString>;
            inst fn IndexOfReference(t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32;
            virtual(36) fn InsertItem(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            ctor fn New();
            inst fn Remove(key: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(37) fn RemoveItem(index: i32);
            inst fn RemoveKey(key: __il::Gc<__il::Il2CppString>);
            virtual(38) fn SetItem(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn TryGetValue(key: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Item(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
        }
    }
}
