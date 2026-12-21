use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomFilterUtil")]
cordl_type! {
    #[il2cpp("", "BloomFilterUtil", feature = "BloomFilterUtil")]
    class BloomFilterUtil: __il::Il2CppObject {
        methods {
            static fn AddBloomFilterEntry<T>(bitMask: T, value: __il::Gc<__il::Il2CppString>, hashCount: i32, hashBits: i32) -> T;
            static fn AddBloomFilterEntryHash<T>(bitMask: T, hash: u32, hashCount: i32, hashBits: i32) -> T;
            static fn ContainsBloomFilterEntry<T>(bitMask: T, value: __il::Gc<__il::Il2CppString>, hashCount: i32, hashBits: i32) -> bool;
            static fn ContainsBloomFilterEntryHash<T>(bitMask: T, hash: u32, hashCount: i32, hashBits: i32) -> bool;
            static fn ToBloomFilter_IEnumerable_1_1<T>(strings: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, hashCount: i32, hashBits: i32) -> T = "ToBloomFilter";
            static fn ToBloomFilter_IEnumerable_1_2<T>(hashes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<u32>>, hashCount: i32, hashBits: i32) -> T = "ToBloomFilter";
            static fn ToBloomFilter_Il2CppString0<T>(value: __il::Gc<__il::Il2CppString>, hashCount: i32, hashBits: i32) -> T = "ToBloomFilter";
        }
    }
}
