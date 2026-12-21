use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+BurstRuntime")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstRuntime", feature = "Unity+Burst+BurstRuntime")]
    class BurstRuntime: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Burst+BurstRuntime+HashCode32_1")]
            pub HashCode32_1<T> = crate::Unity::Burst::BurstRuntime_HashCode32_1<T>;
            #[cfg(feature = "Unity+Burst+BurstRuntime+HashCode64_1")]
            pub HashCode64_1<T> = crate::Unity::Burst::BurstRuntime_HashCode64_1<T>;
            #[cfg(feature = "Unity+Burst+BurstRuntime+PreserveAttribute")]
            pub PreserveAttribute = crate::Unity::Burst::BurstRuntime_PreserveAttribute;
        }
        methods {
            static fn GetHashCode32_0<T>() -> i32 = "GetHashCode32";
            static fn GetHashCode32_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> i32 = "GetHashCode32";
            static fn GetHashCode64_0<T>() -> i64 = "GetHashCode64";
            static fn GetHashCode64_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> i64 = "GetHashCode64";
            static fn GetUTF8LiteralPointer(str: __il::Gc<__il::Il2CppString>, byteCount: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            static fn HashStringWithFNV1A32(text: __il::Gc<__il::Il2CppString>) -> i32;
            static fn HashStringWithFNV1A64(text: __il::Gc<__il::Il2CppString>) -> i64;
            static fn Initialize();
            static fn LoadAdditionalLibrary(pathToLibBurstGenerated: __il::Gc<__il::Il2CppString>) -> bool;
            static fn LoadAdditionalLibraryInternal(pathToLibBurstGenerated: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Log(message: __il::Gc<__il::Il2CppObject>, logType: i32, fileName: __il::Gc<__il::Il2CppObject>, lineNumber: i32);
            static fn PreventRequiredAttributeStrip();
            static fn RuntimeLog(message: __il::Gc<__il::Il2CppObject>, logType: i32, fileName: __il::Gc<__il::Il2CppObject>, lineNumber: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstRuntime+HashCode32_1")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstRuntime/HashCode32`1", feature = "Unity+Burst+BurstRuntime+HashCode32_1")]
    struct BurstRuntime_HashCode32_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstRuntime+HashCode64_1")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstRuntime/HashCode64`1", feature = "Unity+Burst+BurstRuntime+HashCode64_1")]
    struct BurstRuntime_HashCode64_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstRuntime+PreserveAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstRuntime/PreserveAttribute", feature = "Unity+Burst+BurstRuntime+PreserveAttribute")]
    class BurstRuntime_PreserveAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
