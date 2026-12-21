use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AYellowpaper+SerializedCollections+SerializedDictionaryAttribute")]
cordl_type! {
    #[il2cpp("AYellowpaper.SerializedCollections", "SerializedDictionaryAttribute", feature = "AYellowpaper+SerializedCollections+SerializedDictionaryAttribute")]
    class SerializedDictionaryAttribute: crate::System::Attribute {
        fields {
            pub KeyName: __il::Gc<__il::Il2CppString>,
            pub ValueName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(keyName: __il::Gc<__il::Il2CppString>, valueName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(keyName: __il::Gc<__il::Il2CppString>, valueName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
