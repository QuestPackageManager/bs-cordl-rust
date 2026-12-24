use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AYellowpaper+SerializedCollections+IKeyable")]
cordl_type! {
    #[il2cpp("AYellowpaper.SerializedCollections", "IKeyable", feature = "AYellowpaper+SerializedCollections+IKeyable")]
    interface IKeyable, contract = IKeyable_Methods {
        methods {
            virtual(3) fn AddKey(key: __il::Gc<__il::Il2CppObject>);
            virtual(7) fn GetCount() -> i32;
            virtual(6) fn GetKeyAt(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn GetOccurences(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<i32>>;
            virtual(0) fn RecalculateOccurences();
            virtual(5) fn RemoveAt(index: i32);
            virtual(8) fn RemoveDuplicates();
            virtual(4) fn RemoveKey(key: __il::Gc<__il::Il2CppObject>);
            virtual(2) fn get_Keys() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
