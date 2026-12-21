use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+SerializationUtils")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "SerializationUtils", feature = "Meta+XR+MultiplayerBlocks+Shared+SerializationUtils")]
    class SerializationUtils: __il::Il2CppObject {
        methods {
            static fn DeserializeFromString<T>(base64: __il::Gc<__il::Il2CppString>) -> T;
            static fn SerializeToString<T>(obj: T) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
