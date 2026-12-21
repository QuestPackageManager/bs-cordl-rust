use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+Utils+CacheDict_2")]
cordl_type! {
    #[il2cpp("System.Dynamic.Utils", "CacheDict`2", feature = "System+Dynamic+Utils+CacheDict_2")]
    class CacheDict_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub _mask: i32,
            pub _entries: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::Utils::CacheDict_2_Entry<TKey, TValue>>>>,
        }
        types {
            #[cfg(feature = "System+Dynamic+Utils+CacheDict_2+Entry")]
            pub Entry = crate::System::Dynamic::Utils::CacheDict_2_Entry<TKey, TValue>;
        }
        methods {
            inst fn Add(key: TKey, value: TValue);
            static fn AlignSize(_cordl_size: i32) -> i32;
            ctor fn New(_cordl_size: i32);
            inst fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(_cordl_size: i32) = ".ctor";
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_System+Dynamic+Utils+CacheDict_2+Entry")]
cordl_type! {
    #[il2cpp("System.Dynamic.Utils", "CacheDict`2/Entry", feature = "System+Dynamic+Utils+CacheDict_2+Entry")]
    class CacheDict_2_Entry<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub _hash: i32,
            pub _key: TKey,
            pub _value: TValue,
        }
        methods {
            ctor fn New(hash: i32, key: TKey, value: TValue);
            inst fn _ctor(hash: i32, key: TKey, value: TValue) = ".ctor";
        }
    }
}
