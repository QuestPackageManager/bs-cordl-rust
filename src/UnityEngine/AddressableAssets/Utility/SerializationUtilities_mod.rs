use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+Utility+SerializationUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Utility", "SerializationUtilities", feature = "UnityEngine+AddressableAssets+Utility+SerializationUtilities")]
    class SerializationUtilities: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+AddressableAssets+Utility+SerializationUtilities+ObjectType")]
            pub ObjectType = crate::UnityEngine::AddressableAssets::Utility::SerializationUtilities_ObjectType;
        }
        methods {
            static fn ReadInt32FromByteArray(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn ReadObjectFromByteArray(keyData: __il::Gc<__il::Il2CppArray<u8>>, dataIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn WriteInt32ToByteArray(data: __il::Gc<__il::Il2CppArray<u8>>, val: i32, offset: i32) -> i32;
            static fn WriteObjectToByteList(obj: __il::Gc<__il::Il2CppObject>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<u8>>) -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+Utility+SerializationUtilities+ObjectType"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Utility", "SerializationUtilities/ObjectType")]
    enum SerializationUtilities_ObjectType: i32 {
        AsciiString = 0i32,
        Hash128 = 5i32,
        Int32 = 4i32,
        JsonObject = 7i32,
        Type = 6i32,
        UInt16 = 2i32,
        UInt32 = 3i32,
        UnicodeString = 1i32,
    }
}
