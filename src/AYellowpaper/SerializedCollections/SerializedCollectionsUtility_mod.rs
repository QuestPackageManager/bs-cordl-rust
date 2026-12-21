use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AYellowpaper+SerializedCollections+SerializedCollectionsUtility")]
cordl_type! {
    #[il2cpp("AYellowpaper.SerializedCollections", "SerializedCollectionsUtility", feature = "AYellowpaper+SerializedCollections+SerializedCollectionsUtility")]
    class SerializedCollectionsUtility: __il::Il2CppObject {
        methods {
            static fn IsValidKey(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn KeysAreEqual<T>(key: T, otherKey: __il::Gc<__il::Il2CppObject>) -> bool;
        }
    }
}
