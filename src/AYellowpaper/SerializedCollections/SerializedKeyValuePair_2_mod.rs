use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AYellowpaper+SerializedCollections+SerializedKeyValuePair_2")]
cordl_type! {
    #[il2cpp("AYellowpaper.SerializedCollections", "SerializedKeyValuePair`2", feature = "AYellowpaper+SerializedCollections+SerializedKeyValuePair_2")]
    struct SerializedKeyValuePair_2<TKey, TValue> {
        fields {
            pub Key: TKey,
            pub Value: TValue,
        }
        methods {
            inst fn _ctor(key: TKey, value: TValue) = ".ctor";
        }
    }
}
