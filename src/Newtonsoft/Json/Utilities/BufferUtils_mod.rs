use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+BufferUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "BufferUtils", feature = "Newtonsoft+Json+Utilities+BufferUtils")]
    class BufferUtils: __il::Il2CppObject {
        methods {
            static fn EnsureBufferSize(bufferPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>, _cordl_size: i32, buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            static fn RentBuffer(bufferPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>, minSize: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            static fn ReturnBuffer(bufferPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>, buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
        }
    }
}
